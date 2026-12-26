//! Works out values before anything runs, for constants and other places that need that.
//!
//! This runs the code of the library itself, with the same results as in Scratch. Functions of the script only work
//! while the project runs, because constants come before them.

use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use super::{
    Call, Case, Checker, Expr, FunctionBody, FunctionId, Hook, Initial, Operand, Parts, Source, Stmt, Stored,
    StructValue, Ty, VarId, evaluate,
};
use crate::diagnostics::{Result, Span, fail};
use crate::fold;
use crate::letters;
use crate::lower::Operator;
use crate::syntax::ast::{self, BinaryOp, number_text};

/// How much this does before it gives up, which is less than a second.
const MAX_STEPS: usize = 5_000_000;

/// As in Scratch.
const MAX_ITEMS: usize = 200_000;

/// Why a value is not known.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Unknown {
    /// It depends on something that is only there while the project runs.
    Later,
    Infinite,
    NotANumber,
    /// The number of an item, and how many the list has.
    NoItem(f64, usize),
    TooLong,
    /// A function that does not come with the compiler.
    Function(String),
    /// The script has a function with this name, and the call could mean that one.
    Own(String),
    /// One of the two letters that an emoji counts as.
    HalfLetter,
}

impl Unknown {
    /// The error for this. `later` is the one for a value that only the project can work out.
    pub fn message(&self, later: &str) -> String {
        match self {
            Unknown::Later => later.into(),
            Unknown::Infinite => "this comes out as infinity, which a project cannot hold".into(),
            Unknown::NotANumber => "this comes out as something that is not a number, as `0 / 0` does".into(),
            Unknown::NoItem(_, 0) => "this needs an item of a list that is empty".into(),
            Unknown::NoItem(index, _) if *index < 0.0 => {
                format!("this needs item {} of a list, but the first one is item 0", number_text(*index))
            }
            Unknown::NoItem(index, length) => format!(
                "this needs item {} of a list whose last one is item {}, because the first one is item 0",
                number_text(*index),
                length - 1
            ),
            Unknown::TooLong => "this takes too long to work out before anything runs".into(),
            Unknown::Function(name) => {
                format!("`{name}` only works while the project runs, and {later}")
            }
            Unknown::HalfLetter => {
                "an emoji counts as two letters, and there is only one of them in this text".into()
            }
            Unknown::Own(name) => format!(
                "the script has a function `{name}` of its own, which only works while the project runs, and this has \
                 to be known before"
            ),
        }
    }
}

type Found<T> = std::result::Result<T, Unknown>;

/// Text is as in JavaScript, where a letter such as an emoji can be two.
#[derive(Debug, Clone, PartialEq)]
enum Known {
    Number(f64),
    Text(Rc<[u16]>),
    Bool(bool),
    /// An item that a list does not have, as in `Unknown::NoItem`. To blocks, it is an empty text.
    Nothing(f64, usize),
}

/// What is in a variable or list.
enum Part {
    Value(Known),
    List(Vec<Known>),
}

impl Part {
    fn start(self) -> Found<Initial> {
        Ok(match self {
            Part::Value(value) => Initial::Value(written(value)?),
            Part::List(items) => Initial::List(items.into_iter().map(written).collect::<Found<_>>()?),
        })
    }
}

/// How a statement ends.
enum End {
    Normal,
    Break,
    Continue,
    Return(Vec<Known>),
}

/// What a function was given.
#[derive(Default)]
struct Frame {
    params: Vec<Known>,
    /// The lists that its placeholders stand for.
    places: BTreeMap<VarId, VarId>,
}

struct Run<'a, 'b> {
    checker: &'a Checker<'b>,
    values: BTreeMap<VarId, Known>,
    lists: BTreeMap<VarId, Vec<Known>>,
    frames: Vec<Frame>,
    steps: usize,
    /// The lower and upper case letters that `letters` knows.
    letters: Option<[Vec<Known>; 2]>,
}

impl Checker<'_> {
    /// Checks something that has to be known before anything runs. The project does not need whatever this calls. Also
    /// returns what has to run first.
    pub(super) fn in_advance<T>(
        &mut self,
        check: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<(Vec<Stmt>, T)> {
        let calls = self.calls.clone();
        let (pauses, needs_refresh) = (self.pauses, self.needs_refresh.clone());
        let is_outside = std::mem::replace(&mut self.is_in_advance, true);
        let result = self.capture(check);
        self.is_in_advance = is_outside;
        (self.calls, self.pauses, self.needs_refresh) = (calls, pauses, needs_refresh);
        result
    }

    /// The value of something with this type, written out.
    pub(super) fn known_value(&self, before: &[Stmt], value: &Operand, ty: Ty) -> Found<Operand> {
        if let Some(value) = evaluate(value) {
            return Ok(value);
        }
        let mut run = self.run(before)?;
        let values = run.operand(value)?.into_iter().map(written).collect::<Found<Vec<Expr>>>()?;
        Ok(self.shaped(ty, &mut values.into_iter()))
    }

    /// What each part of something starts from, for something with lists in it.
    pub(super) fn known_parts(&self, before: &[Stmt], mut stored: Parts) -> Found<Vec<Initial>> {
        let mut run = self.run(before)?;
        stored.sort_by_key(|(range, _)| range.start);
        let mut starts = Vec::new();
        for (range, source) in &stored {
            for part in run.source(range.len(), source)? {
                starts.push(part.start()?);
            }
        }
        Ok(starts)
    }

    /// What these are after some statements.
    pub(super) fn known_after(&self, statements: &[Stmt], ids: &[VarId]) -> Found<Vec<(VarId, Initial)>> {
        self.run(statements)?.starts(ids)
    }

    fn run(&self, before: &[Stmt]) -> Found<Run<'_, '_>> {
        let mut run = Run {
            checker: self,
            values: BTreeMap::new(),
            lists: BTreeMap::new(),
            frames: vec![Frame::default()],
            steps: 0,
            letters: None,
        };
        run.statements(before)?;
        Ok(run)
    }

    /// Puts the single values of something together again. It has no lists in it.
    fn shaped(&self, ty: Ty, values: &mut impl Iterator<Item = Expr>) -> Operand {
        let Ty::Struct(index) = ty else {
            return Operand::One(values.next().expect("there is a value for each part"));
        };
        let fields = self.structs[index].fields.iter().map(|field| self.shaped(field.ty, values));
        let fields: Vec<Operand> = fields.collect();
        let order = (0..fields.len()).collect();
        Operand::Struct(StructValue::New(fields, order))
    }

    /// Writes out what a field starts from, so that new structs do not have to work it out again.
    pub(super) fn written_out(
        &self,
        ty: Ty,
        is_list: bool,
        parts: &mut VecDeque<Initial>,
        span: Span,
    ) -> ast::Expr {
        let expr = |kind| ast::Expr { kind, span, depth: 1 };
        let name = |text: &str| ast::Name { text: text.into(), span };
        let create = |index: usize, args: Vec<ast::Expr>| {
            let labels = vec![None; args.len()];
            let call = ast::Call::new(name(self.short_name(index)), args, labels);
            call.made.set(Some(index));
            expr(ast::ExprKind::Call(call))
        };
        if is_list {
            let lists: Vec<Vec<Expr>> = parts.drain(..self.types(ty).len()).map(items_of).collect();
            let items = (0..lists[0].len()).map(|index| {
                let mut item = lists.iter().map(|list| Initial::Value(list[index].clone())).collect();
                self.written_out(ty, false, &mut item, span)
            });
            return expr(ast::ExprKind::List(items.collect()));
        }
        if let Ty::Struct(index) = ty {
            let structure = &self.structs[index];
            if let Some(item) = structure.grid {
                let lists: Vec<Vec<Expr>> = parts.drain(..self.types(item).len()).map(items_of).collect();
                let ends = parts.pop_front().map(items_of).expect("every list of lists has one");
                let mut start = 0;
                let rows = ends.iter().map(|end| {
                    let Expr::Number(end) = end else { unreachable!("it is a number of items") };
                    let range = start..*end as usize;
                    start = range.end;
                    let mut row =
                        lists.iter().map(|list| Initial::List(list[range.clone()].to_vec())).collect();
                    self.written_out(item, true, &mut row, span)
                });
                return expr(ast::ExprKind::List(rows.collect()));
            }
            let fields = structure.fields.iter();
            let args = fields.map(|field| self.written_out(field.ty, field.is_list, parts, span));
            let args: Vec<ast::Expr> = args.collect();
            let Some(item) = structure.table else { return create(index, args) };
            // Each field is a list with its values in all items.
            let mut fields: Vec<_> = args
                .into_iter()
                .map(|field| match field.kind {
                    ast::ExprKind::List(values) => values.into_iter(),
                    _ => unreachable!("it is a list"),
                })
                .collect();
            let items = (0..fields[0].len())
                .map(|_| create(item, fields.iter_mut().filter_map(Iterator::next).collect()));
            return expr(ast::ExprKind::List(items.collect()));
        }
        let Some(Initial::Value(value)) = parts.pop_front() else { unreachable!("it is not a list") };
        expr(match (value, ty) {
            (Expr::Text(value), Ty::Enum(index)) => {
                let object = expr(ast::ExprKind::Variable(self.enums[index].name.clone()));
                ast::ExprKind::Field { object: Box::new(object), field: name(&value) }
            }
            (Expr::Text(text), _) => ast::ExprKind::Text(text),
            (Expr::Number(value), _) => ast::ExprKind::Number { value, has_point: false },
            (Expr::Bool(value), _) => ast::ExprKind::Bool(value),
            (value, _) => unreachable!("not written out: {value:?}"),
        })
    }

    /// Whether a call with this many values could mean a function that the script declares, but that is not known yet.
    fn could_be_own(&self, name: &str, count: usize) -> bool {
        !self.from_stage
            && self.current.is_none()
            && self.event.is_none()
            && self.declares_function(name, count)
    }

    /// The same as `known_value`, or an error.
    pub(super) fn known_or_fail(
        &mut self,
        span: Span,
        later: &str,
        check: impl FnOnce(&mut Self) -> Result<(Operand, Ty)>,
    ) -> Result<(Operand, Ty)> {
        let (before, (value, ty)) = self.in_advance(check)?;
        match self.known_value(&before, &value, ty) {
            Ok(value) => Ok((value, ty)),
            Err(unknown) => fail(span, unknown.message(later)),
        }
    }
}

impl Run<'_, '_> {
    /// What the project has for these.
    fn starts(&mut self, ids: &[VarId]) -> Found<Vec<(VarId, Initial)>> {
        let mut starts = Vec::new();
        for id in ids {
            let part = match self.checker.variables[id.0].is_list {
                true => Part::List(self.list(*id)?.clone()),
                false => Part::Value(self.variable(*id)?),
            };
            starts.push((*id, part.start()?));
        }
        Ok(starts)
    }

    fn step(&mut self, count: usize) -> Found<()> {
        self.steps += count;
        if self.steps > MAX_STEPS { Err(Unknown::TooLong) } else { Ok(()) }
    }

    /// What a placeholder of a function stands for.
    fn place(&self, id: VarId) -> VarId {
        let frame = self.frames.last().expect("there is always one");
        frame.places.get(&id).copied().unwrap_or(id)
    }

    fn variable(&mut self, id: VarId) -> Found<Known> {
        let id = self.place(id);
        if let Some(value) = self.values.get(&id) {
            return Ok(value.clone());
        }
        match self.checker.constants.get(&id) {
            Some(Initial::Value(value)) => literal(value),
            _ => Err(Unknown::Later),
        }
    }

    fn list(&mut self, id: VarId) -> Found<&mut Vec<Known>> {
        let id = self.place(id);
        if !self.lists.contains_key(&id) {
            let Some(Initial::List(items)) = self.checker.constants.get(&id) else {
                return Err(Unknown::Later);
            };
            self.lists.insert(id, items.iter().map(literal).collect::<Found<_>>()?);
        }
        Ok(self.lists.get_mut(&id).expect("it was just added"))
    }

    fn item(&mut self, list: VarId, index: f64) -> Found<Known> {
        let is_library = self.is_library();
        let list = self.list(list)?;
        match place_of(index, list.len()) {
            Some(place) => Ok(list[place].clone()),
            None if is_library => Ok(Known::Nothing(index, list.len())),
            None => Err(Unknown::NoItem(index, list.len())),
        }
    }

    /// Whether this runs a function. The ones of the library know what they do with items that are not there, but in the
    /// script, that is a mistake.
    fn is_library(&self) -> bool {
        self.frames.len() > 1
    }

    fn statements(&mut self, statements: &[Stmt]) -> Found<End> {
        for statement in statements {
            let end = self.statement(statement)?;
            if !matches!(end, End::Normal) {
                return Ok(end);
            }
        }
        Ok(End::Normal)
    }

    fn statement(&mut self, statement: &Stmt) -> Found<End> {
        self.step(1)?;
        match statement {
            Stmt::Set(ids, value, _) => {
                let values = self.operand(value)?;
                self.set(ids, values);
            }
            Stmt::Change(id, value, _) => {
                let (old, value) = (self.variable(*id)?, self.expr(value)?);
                let sum = finite_or_infinite(number(&old) + number(&value))?;
                self.set(&[*id], vec![sum]);
            }
            Stmt::Store(stored) => self.store(stored)?,
            Stmt::Fill(ids, items) => {
                let lists = self.items(ids.len(), items)?;
                for (id, items) in ids.iter().zip(lists) {
                    let id = self.place(*id);
                    self.lists.insert(id, items);
                }
            }
            Stmt::Add(ids, value) => {
                let values = self.operand(value)?;
                self.each_list(ids, values, |list, value| {
                    if list.len() < MAX_ITEMS {
                        list.push(value);
                    }
                })?;
            }
            Stmt::Insert(ids, index, value) => {
                let (index, values) = (self.number(index)?, self.operand(value)?);
                self.each_list(ids, values, |list, value| {
                    if let Some(place) = place_of(index, list.len() + 1) {
                        list.insert(place, value);
                        list.truncate(MAX_ITEMS);
                    }
                })?;
            }
            Stmt::Replace(ids, index, value) => {
                let (index, values) = (self.number(index)?, self.operand(value)?);
                self.each_list(ids, values, |list, value| {
                    if let Some(place) = place_of(index, list.len()) {
                        list[place] = value;
                    }
                })?;
            }
            Stmt::Update(id, index, op, value) => {
                let index = self.number(index)?;
                let (old, value) = (self.item(*id, index)?, self.expr(value)?);
                let value = match (op, &old) {
                    (BinaryOp::Add, Known::Text(_)) => self.join([&old, &value])?,
                    _ => calculated(*op, number(&old), number(&value))?,
                };
                let list = self.list(*id)?;
                if let Some(place) = place_of(index, list.len()) {
                    list[place] = value;
                }
            }
            Stmt::Remove(ids, index) => {
                let index = self.number(index)?;
                for id in ids {
                    let list = self.list(*id)?;
                    if let Some(place) = place_of(index, list.len()) {
                        list.remove(place);
                    }
                }
            }
            Stmt::Call(call) => {
                self.call(call)?;
            }
            Stmt::Break => return Ok(End::Break),
            Stmt::Continue => return Ok(End::Continue),
            Stmt::Return(value) => {
                let values = value.as_ref().map(|value| self.operand(value)).transpose()?;
                return Ok(End::Return(values.unwrap_or_default()));
            }
            Stmt::If(condition, yes, no) => {
                let side = if self.is_true(condition)? { yes } else { no };
                return self.statements(side);
            }
            Stmt::While(condition, body) => {
                while self.is_true(condition)? {
                    match self.statements(body)? {
                        End::Break => break,
                        End::Return(values) => return Ok(End::Return(values)),
                        End::Normal | End::Continue => {}
                    }
                }
            }
            Stmt::Repeat(count, body) => {
                let mut left = fold::round(self.number(count)?);
                while left > 0.0 {
                    self.step(1)?;
                    if let End::Return(values) = self.statements(body)? {
                        return Ok(End::Return(values));
                    }
                    left -= 1.0;
                }
            }
            Stmt::For { start, condition, step, body, .. } => {
                self.statement(start)?;
                while self.is_true(condition)? {
                    match self.statements(body)? {
                        End::Break => break,
                        End::Return(values) => return Ok(End::Return(values)),
                        End::Normal | End::Continue => {}
                    }
                    self.statement(step)?;
                }
            }
            Stmt::At(_) => {}
            Stmt::Show(..)
            | Stmt::Print(_)
            | Stmt::Fail(..)
            | Stmt::Send { .. }
            | Stmt::Hook(_)
            | Stmt::WaitUntil(_) => {
                return Err(Unknown::Later);
            }
        }
        Ok(End::Normal)
    }

    fn set(&mut self, ids: &[VarId], values: Vec<Known>) {
        for (id, value) in ids.iter().zip(values) {
            let id = self.place(*id);
            self.values.insert(id, value);
        }
    }

    /// Everything is worked out before anything changes.
    fn store(&mut self, stored: &[Stored]) -> Found<()> {
        let mut parts = Vec::new();
        for Stored { ids, value } in stored {
            let values = self.source(ids.len(), value)?;
            parts.extend(ids.iter().map(|id| self.place(*id)).zip(values));
        }
        for (id, part) in parts {
            match part {
                Part::Value(value) => _ = self.values.insert(id, value),
                Part::List(items) => _ = self.lists.insert(id, items),
            }
        }
        Ok(())
    }

    /// What this many variables or lists get from a source.
    fn source(&mut self, count: usize, source: &Source) -> Found<Vec<Part>> {
        match source {
            Source::Value(value) => Ok(self.operand(value)?.into_iter().map(Part::Value).collect()),
            Source::Items(items) => Ok(self.items(count, items)?.into_iter().map(Part::List).collect()),
            Source::List(lists) => {
                let mut parts = Vec::new();
                for list in lists {
                    let items = self.list(*list)?.clone();
                    self.step(items.len())?;
                    parts.push(Part::List(items));
                }
                Ok(parts)
            }
        }
    }

    /// A list for each part of these items.
    fn items(&mut self, parts: usize, items: &[Operand]) -> Found<Vec<Vec<Known>>> {
        let mut lists = vec![Vec::new(); parts];
        for item in items {
            let values = self.operand(item)?;
            lists.iter_mut().zip(values).for_each(|(list, value)| list.push(value));
        }
        Ok(lists)
    }

    fn each_list(
        &mut self,
        ids: &[VarId],
        values: Vec<Known>,
        change: impl Fn(&mut Vec<Known>, Known),
    ) -> Found<()> {
        for (id, value) in ids.iter().zip(values) {
            change(self.list(*id)?, value);
        }
        Ok(())
    }

    fn call(&mut self, call: &Call) -> Found<Vec<Known>> {
        let checker = self.checker;
        let FunctionId(index) = call.function;
        let function = &checker.functions[index];
        if !function.in_library {
            return Err(Unknown::Function(function.name.clone()));
        }
        if call.places.iter().any(|place| place.is_item) {
            return Err(Unknown::Later);
        }
        if !self.is_library() && checker.could_be_own(&function.name, call.args.len() + call.places.len()) {
            return Err(Unknown::Own(function.name.clone()));
        }
        let mut frame = Frame::default();
        for arg in &call.args {
            frame.params.append(&mut self.operand(arg)?);
        }
        self.statements(&call.before)?;
        for (own, given) in function.places.iter().zip(&call.places) {
            let given = given.parts.iter().map(|part| self.place(*part)).collect::<Vec<_>>();
            frame.places.extend(own.parts.iter().copied().zip(given));
        }
        self.frames.push(frame);
        let result = match &function.body {
            FunctionBody::Block { statements } => self.statements(statements).map(|end| match end {
                End::Return(values) => values,
                _ => Vec::new(),
            }),
            FunctionBody::Binding(hook) => self.hook(hook).map(|value| vec![value]),
        };
        self.frames.pop();
        let values = result?;
        match values.iter().find(|value| matches!(value, Known::Nothing(..))) {
            Some(Known::Nothing(index, length)) if !self.is_library() => {
                Err(Unknown::NoItem(*index, *length))
            }
            _ => Ok(values),
        }
    }

    /// The blocks that always give the same result.
    fn hook(&mut self, hook: &Hook) -> Found<Known> {
        let slot = |key: &str| hook.slots.iter().find(|slot| slot.key == key).map(|slot| &slot.value);
        let (first, second) = match hook.opcode.as_str() {
            "operator_round" => ("NUM", None),
            "operator_mathop" => ("NUM", Some("OPERATOR")),
            "operator_length" => ("STRING", None),
            "operator_letter_of" => ("LETTER", Some("STRING")),
            "operator_contains" => ("STRING1", Some("STRING2")),
            "operator_equals" | "operator_lt" => ("OPERAND1", Some("OPERAND2")),
            _ => return Err(Unknown::Later),
        };
        let first = self.expr(slot(first).ok_or(Unknown::Later)?)?;
        let second = match second {
            Some(key) => self.expr(slot(key).ok_or(Unknown::Later)?)?,
            None => Known::Bool(false),
        };
        Ok(match hook.opcode.as_str() {
            "operator_round" => finite_or_infinite(fold::round(number(&first)))?,
            "operator_mathop" => finite_or_infinite(math(&string(&second), number(&first))?)?,
            "operator_length" => Known::Number(text(&first).len() as f64),
            "operator_letter_of" => {
                let (place, letters) = (number(&first) - 1.0, text(&second));
                let is_there = place >= 0.0 && place < letters.len() as f64;
                let letter = if is_there { &letters[place as usize..=place as usize] } else { &[] };
                Known::Text(letter.into())
            }
            "operator_contains" => {
                let (whole, part) = (string(&first).to_lowercase(), string(&second).to_lowercase());
                self.step(whole.len() / 16)?;
                Known::Bool(whole.contains(&part))
            }
            opcode => {
                // Scratch compares two texts that look like numbers in another way.
                if !is_word(&first) && !is_word(&second) {
                    return Err(Unknown::Later);
                }
                let sides = [first, second]
                    .map(|side| -> Vec<u16> { string(&side).to_lowercase().encode_utf16().collect() });
                Known::Bool(if opcode == "operator_lt" { sides[0] < sides[1] } else { sides[0] == sides[1] })
            }
        })
    }

    fn operand(&mut self, value: &Operand) -> Found<Vec<Known>> {
        match value {
            Operand::One(value) => Ok(vec![self.expr(value)?]),
            Operand::Struct(value) => self.structure(value),
        }
    }

    /// The single values of a struct.
    fn structure(&mut self, value: &StructValue) -> Found<Vec<Known>> {
        match value {
            StructValue::Variables(ids) => ids.iter().map(|id| self.variable(*id)).collect(),
            StructValue::Params(range) => {
                let frame = self.frames.last().expect("there is always one");
                frame.params.get(range.clone()).map(<[Known]>::to_vec).ok_or(Unknown::Later)
            }
            StructValue::Item(lists, index) => {
                let index = self.number(index)?;
                lists.iter().map(|list| self.item(*list, index)).collect()
            }
            StructValue::New(fields, _) => {
                let mut values = Vec::new();
                for field in fields {
                    values.append(&mut self.operand(field)?);
                }
                Ok(values)
            }
            StructValue::Call(call) => self.call(call),
            StructValue::Part(value, range) => Ok(self.structure(value)?[range.clone()].to_vec()),
            StructValue::After(before, value) => {
                self.statements(before)?;
                self.structure(value)
            }
            StructValue::Choose(condition, yes, no) => {
                let side = if self.is_true(condition)? { yes } else { no };
                self.structure(side)
            }
        }
    }

    fn number(&mut self, value: &Expr) -> Found<f64> {
        Ok(number(&self.expr(value)?))
    }

    fn is_true(&mut self, condition: &Expr) -> Found<bool> {
        match self.expr(condition)? {
            Known::Bool(value) => Ok(value),
            _ => Err(Unknown::Later),
        }
    }

    fn join<const N: usize>(&mut self, parts: [&Known; N]) -> Found<Known> {
        let parts = parts.map(text);
        // Long texts take longer to copy.
        self.step(parts.iter().map(|part| part.len()).sum::<usize>() / 16)?;
        Ok(Known::Text(parts.concat().into()))
    }

    fn expr(&mut self, value: &Expr) -> Found<Known> {
        self.step(1)?;
        Ok(match value {
            Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) => literal(value)?,
            Expr::Variable(id) => self.variable(*id)?,
            Expr::Param(index) => {
                let frame = self.frames.last().expect("there is always one");
                frame.params.get(*index).cloned().ok_or(Unknown::Later)?
            }
            Expr::Call(call) => self.call(call)?.pop().ok_or(Unknown::Later)?,
            Expr::Hook(hook) => self.hook(hook)?,
            Expr::Negate(value) => Known::Number(0.0 - self.number(value)?),
            Expr::Not(value) => Known::Bool(!self.is_true(value)?),
            Expr::Binary(BinaryOp::And, left, right) => {
                Known::Bool(self.is_true(left)? && self.is_true(right)?)
            }
            Expr::Binary(BinaryOp::Or, left, right) => {
                Known::Bool(self.is_true(left)? || self.is_true(right)?)
            }
            Expr::Binary(op, left, right) => {
                let (left, right) = (self.expr(left)?, self.expr(right)?);
                match op {
                    BinaryOp::Equal => Known::Bool(left == right),
                    BinaryOp::NotEqual => Known::Bool(left != right),
                    _ => calculated(*op, number(&left), number(&right))?,
                }
            }
            Expr::Join(left, right) => {
                let (left, right) = (self.expr(left)?, self.expr(right)?);
                self.join([&left, &right])?
            }
            Expr::Item(list, index) => {
                let index = self.number(index)?;
                self.item(*list, index)?
            }
            Expr::Length(list) => Known::Number(self.list(*list)?.len() as f64),
            Expr::Cell(ends, row, column) => {
                let (row, column) = (self.number(row)?, self.number(column)?.floor());
                let (start, end) = self.row(*ends, row)?;
                match place_of(column, (end - start) as usize) {
                    Some(_) => Known::Number(start + column),
                    None if self.is_library() => Known::Number(-1.0),
                    None => return Err(Unknown::NoItem(column, (end - start) as usize)),
                }
            }
            Expr::RowLength(ends, row) => {
                let row = self.number(row)?;
                let (start, end) = self.row(*ends, row)?;
                Known::Number(end - start)
            }
            Expr::After(before, value) => {
                self.statements(before)?;
                self.expr(value)?
            }
            Expr::Choose(condition, yes, no) => {
                let side = if self.is_true(condition)? { yes } else { no };
                self.expr(side)?
            }
            Expr::Contains(lists, value, _) => Known::Bool(self.search(lists, value)?.is_some()),
            Expr::IndexOf(lists, value, _) => {
                Known::Number(self.search(lists, value)?.map_or(-1.0, |place| place as f64))
            }
            Expr::IsNum(value) => Known::Bool(match self.expr(value)? {
                Known::Number(_) => true,
                Known::Text(letters) => {
                    let text = String::from_utf16_lossy(&letters);
                    !trimmed(&text).is_empty() && parsed(&text).is_some()
                }
                Known::Bool(_) | Known::Nothing(..) => false,
            }),
            Expr::PlaceInAlphabet(letter) => {
                let letter = string(&self.expr(letter)?).to_lowercase();
                let [lower, _] = self.letters();
                let place = lower.iter().position(|other| string(other) == letter);
                Known::Number(place.map_or(0.0, |place| place as f64 + 1.0))
            }
            Expr::Letter(case, place) => {
                let place = self.number(place)? - 1.0;
                let letters = &self.letters()[usize::from(*case == Case::Upper)];
                match place_of(place, letters.len()) {
                    Some(place) => letters[place].clone(),
                    None => Known::Text([].into()),
                }
            }
            Expr::SameText(left, right) => {
                let (left, right) = (self.expr(left)?, self.expr(right)?);
                Known::Bool(text(&left) == text(&right))
            }
            Expr::SameStruct(left, right, _) => Known::Bool(self.structure(left)? == self.structure(right)?),
            Expr::Part(value, index) => self.structure(value)?.swap_remove(*index),
            Expr::StructText(value, texts) => {
                let mut whole: Vec<u16> = Vec::new();
                let values = self.structure(value)?;
                let values = values.iter().map(text).chain([[].into()]);
                for (before, value) in texts.iter().zip(values) {
                    whole.extend(before.encode_utf16());
                    whole.extend(value.iter());
                }
                Known::Text(whole.into())
            }
        })
    }

    /// How many items there are before a row of a list of lists, and up to its end.
    fn row(&mut self, ends: VarId, row: f64) -> Found<(f64, f64)> {
        let ends = self.list(ends)?;
        let place = place_of(row, ends.len()).ok_or(Unknown::NoItem(row, ends.len()))?;
        let start = if place == 0 { 0.0 } else { number(&ends[place - 1]) };
        Ok((start, number(&ends[place])))
    }

    /// The place of the first item that is the same as this. If it is a struct, there is a list for each part.
    fn search(&mut self, lists: &[VarId], value: &Operand) -> Found<Option<usize>> {
        let values = self.operand(value)?;
        let count = self.list(lists[0])?.len();
        self.step(count)?;
        'items: for place in 0..count {
            for (list, value) in lists.iter().zip(&values) {
                if self.list(*list)?[place] != *value {
                    continue 'items;
                }
            }
            return Ok(Some(place));
        }
        Ok(None)
    }

    fn letters(&mut self) -> &[Vec<Known>; 2] {
        self.letters.get_or_insert_with(|| {
            let [(_, upper), (_, lower), ..] = letters::lists().with_items();
            [lower, upper].map(|letters| letters.iter().map(|letter| known_text(letter)).collect())
        })
    }
}

fn items_of(list: Initial) -> Vec<Expr> {
    match list {
        Initial::List(items) => items,
        Initial::Value(value) => unreachable!("not a list: {value:?}"),
    }
}

fn known_text(text: &str) -> Known {
    Known::Text(text.encode_utf16().collect())
}

fn literal(value: &Expr) -> Found<Known> {
    Ok(match value {
        Expr::Number(value) => Known::Number(*value),
        Expr::Text(text) => known_text(text),
        Expr::Bool(value) => Known::Bool(*value),
        _ => return Err(Unknown::Later),
    })
}

/// A result as the project holds it.
fn written(value: Known) -> Found<Expr> {
    Ok(match value {
        Known::Text(letters) => Expr::Text(String::from_utf16(&letters).map_err(|_| Unknown::HalfLetter)?),
        Known::Bool(value) => Expr::Bool(value),
        Known::Nothing(index, length) => return Err(Unknown::NoItem(index, length)),
        Known::Number(value) if value.is_infinite() => return Err(Unknown::Infinite),
        // This only changes a negative zero.
        Known::Number(value) => Expr::Number(value + 0.0),
    })
}

/// Fails for whatever is not a number, which Scratch goes on with as if it was 0.
fn finite_or_infinite(value: f64) -> Found<Known> {
    if value.is_nan() { Err(Unknown::NotANumber) } else { Ok(Known::Number(value)) }
}

fn calculated(op: BinaryOp, left: f64, right: f64) -> Found<Known> {
    let operator = match op {
        BinaryOp::Add => Operator::Add,
        BinaryOp::Subtract => Operator::Subtract,
        BinaryOp::Multiply => Operator::Multiply,
        BinaryOp::Divide => Operator::Divide,
        BinaryOp::Modulo => Operator::Modulo,
        BinaryOp::Less => return Ok(Known::Bool(left < right)),
        BinaryOp::LessEqual => return Ok(Known::Bool(left <= right)),
        BinaryOp::Greater => return Ok(Known::Bool(left > right)),
        BinaryOp::GreaterEqual => return Ok(Known::Bool(left >= right)),
        BinaryOp::Equal | BinaryOp::NotEqual | BinaryOp::And | BinaryOp::Or => return Err(Unknown::Later),
    };
    finite_or_infinite(fold::exact(operator, left, right).ok_or(Unknown::Later)?)
}

/// The block for functions such as `sin`. Like Scratch, this rounds some of them, and takes degrees.
fn math(name: &str, value: f64) -> Found<f64> {
    let rounded = |value: f64| format!("{value:.10}").parse::<f64>().expect("it is a number");
    let radians = std::f64::consts::PI * value / 180.0;
    let degrees = |angle: f64| angle * 180.0 / std::f64::consts::PI;
    Ok(match name {
        "abs" => value.abs(),
        "floor" => value.floor(),
        "ceiling" => value.ceil(),
        "sqrt" => value.sqrt(),
        "sin" => rounded(radians.sin()),
        "cos" => rounded(radians.cos()),
        "tan" => match value % 360.0 {
            -270.0 | 90.0 => f64::INFINITY,
            -90.0 | 270.0 => f64::NEG_INFINITY,
            _ => rounded(radians.tan()),
        },
        "asin" => degrees(value.asin()),
        "acos" => degrees(value.acos()),
        "atan" => degrees(value.atan()),
        "ln" => value.ln(),
        "log" => value.ln() / std::f64::consts::LN_10,
        "e ^" => value.exp(),
        "10 ^" if value.fract() == 0.0 && value.abs() < 300.0 => {
            format!("1e{value}").parse().expect("it is a number")
        }
        "10 ^" => 10f64.powf(value),
        _ => return Err(Unknown::Later),
    })
}

/// Where an item is, if the list has one with this number.
fn place_of(index: f64, length: usize) -> Option<usize> {
    let index = index.floor();
    (index >= 0.0 && index < length as f64).then_some(index as usize)
}

/// As a block that takes text sees it.
fn text(value: &Known) -> Rc<[u16]> {
    match value {
        Known::Text(text) => text.clone(),
        other => string(other).encode_utf16().collect(),
    }
}

fn string(value: &Known) -> String {
    match value {
        Known::Text(letters) => String::from_utf16_lossy(letters),
        Known::Bool(value) => value.to_string(),
        Known::Nothing(..) => String::new(),
        Known::Number(value) if *value == 0.0 => "0".into(),
        Known::Number(value) if value.is_infinite() => {
            if *value > 0.0 {
                "Infinity".into()
            } else {
                "-Infinity".into()
            }
        }
        Known::Number(value) if (1e-6..1e21).contains(&value.abs()) => number_text(*value),
        // JavaScript writes the others with an exponent, as in `1e+30` and `1e-7`.
        Known::Number(value) => {
            let text = format!("{value:e}");
            if text.contains("e-") { text } else { text.replace('e', "e+") }
        }
    }
}

/// As a block that takes a number sees it.
fn number(value: &Known) -> f64 {
    match value {
        Known::Number(value) => *value,
        Known::Bool(value) => f64::from(u8::from(*value)),
        Known::Nothing(..) => 0.0,
        Known::Text(letters) => parsed(&String::from_utf16_lossy(letters)).unwrap_or(0.0),
    }
}

/// Without the spaces around it, as JavaScript sees them.
fn trimmed(text: &str) -> &str {
    let is_space = |letter: char| letter == '\u{feff}' || letter.is_whitespace() && letter != '\u{85}';
    text.trim_matches(is_space)
}

/// The number that JavaScript reads from a text.
fn parsed(text: &str) -> Option<f64> {
    let text = trimmed(text);
    if text.is_empty() {
        return Some(0.0);
    }
    for (prefix, base) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        let start = text.get(..2).map(str::to_lowercase);
        if start.as_deref() == Some(prefix) {
            let digits = text[2..].chars().map(|digit| digit.to_digit(base));
            let digits = digits.collect::<Option<Vec<u32>>>().filter(|digits| !digits.is_empty())?;
            return Some(digits.iter().fold(0.0, |sum, digit| sum * f64::from(base) + f64::from(*digit)));
        }
    }
    match text.strip_prefix(['+', '-']).unwrap_or(text) {
        "Infinity" => Some(if text.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }),
        // Rust also takes words such as "nan".
        digits if digits.bytes().all(|byte| byte.is_ascii_digit() || b".eE+-".contains(&byte)) => {
            text.parse().ok()
        }
        _ => None,
    }
}

/// Whether Scratch never takes this for a number.
fn is_word(value: &Known) -> bool {
    matches!(value, Known::Text(text) if !text.is_empty() && parsed(&String::from_utf16_lossy(text)).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_becomes_numbers_like_in_javascript() {
        for (text, expected) in [
            ("", Some(0.0)),
            (" \t12\n", Some(12.0)),
            ("1e3", Some(1000.0)),
            (".5", Some(0.5)),
            ("5.", Some(5.0)),
            ("+7", Some(7.0)),
            ("0x1F", Some(31.0)),
            ("0b101", Some(5.0)),
            ("-Infinity", Some(f64::NEG_INFINITY)),
            ("-0x1F", None),
            ("0x", None),
            ("inf", None),
            ("nan", None),
            ("infinity", None),
            ("1_000", None),
            ("1,5", None),
            ("1 2", None),
            (".", None),
            ("e5", None),
            ("ä", None),
        ] {
            assert_eq!(parsed(text), expected, "{text}");
        }
    }

    #[test]
    fn numbers_become_text_like_in_javascript() {
        for (value, expected) in [
            (-0.0, "0"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (-1.5e300, "-1.5e+300"),
            (0.000001, "0.000001"),
            (1.5e-7, "1.5e-7"),
            (f64::INFINITY, "Infinity"),
        ] {
            assert_eq!(string(&Known::Number(value)), expected);
        }
    }

    #[test]
    fn math_is_like_in_scratch() {
        for (name, value, expected) in [
            ("sin", 30.0, 0.5),
            ("cos", 90.0, 0.0),
            ("tan", 45.0, 1.0),
            ("tan", -270.0, f64::INFINITY),
            ("tan", 270.0, f64::NEG_INFINITY),
            ("10 ^", -3.0, 0.001),
            ("ceiling", -3.5, -3.0),
        ] {
            assert_eq!(math(name, value), Ok(expected), "{name} {value}");
        }
    }
}

//! Gives functions that take lists or change what they are given a version of their own for each list or variable.
//!
//! Scratch has no way to give a list or variable to a custom block. The blocks of such a function therefore have to name
//! it, and there is one custom block for each one that the script gives it. Items of the same list share one, which gets
//! the number of the item. While a script is checked, the function works with placeholders instead, which this replaces.

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostics::{Result, Span, fail};
use crate::order;
use crate::sema::{
    Call, Expr, Function, FunctionBody, FunctionId, Hook, Operand, Place, Scope, Script, Shared, Source,
    Stmt, Stored, StructValue, Type, VarId, Variable,
};
use crate::syntax::ast::BinaryOp;

/// Functions that give their own variables to others can need twice as many versions at each step.
const MAX_INSTANCES: usize = 1000;

/// Returns the script without placeholders, or nothing if it has none.
pub fn fill_in(script: &Script) -> Result<Option<Script>> {
    if script.functions.iter().all(|function| function.places.is_empty()) {
        return Ok(None);
    }
    let mut instances = Instances {
        script,
        variables: script.variables.clone(),
        functions: Vec::new(),
        known: BTreeMap::new(),
        too_many: None,
    };
    // Every version of a function gets its own.
    for variable in &mut instances.variables {
        if let Scope::Function(id) = variable.scope
            && !script.functions[id.0].places.is_empty()
        {
            variable.scope = Scope::Placeholder(id);
        }
    }
    for (index, function) in script.functions.iter().enumerate() {
        if function.places.is_empty() {
            instances.instance(index, Vec::new(), function.span);
        }
    }
    let mut events = script.events.clone();
    for event in &mut events {
        event.calls = instances.fill(&mut event.body, Filled::default(), None);
    }
    if let Some(span) = instances.too_many {
        return fail(
            span,
            format!("the lists and `ref` parameters here would need more than {MAX_INSTANCES} custom blocks"),
        );
    }
    let Instances { mut variables, functions, .. } = instances;
    let mut functions: Vec<(usize, usize, Function)> = functions
        .into_iter()
        .enumerate()
        .map(|(id, (original, function))| (original, id, function.expect("every one was finished")))
        .collect();
    // This is mostly the right order already, and keeps the versions of a function together.
    functions.sort_by_key(|(original, id, _)| (*original, *id));
    let mut places = vec![0; functions.len()];
    for (place, (_, id, _)) in functions.iter().enumerate() {
        places[*id] = place;
    }
    let mut functions: Vec<Function> = functions.into_iter().map(|(.., function)| function).collect();
    order::renumber(&mut functions, &mut variables, &mut events, &places);
    // With other lists, functions can call each other in another way.
    order::arrange(&mut functions, &mut variables, &mut events);
    mark_used(&mut functions, events.iter().flat_map(|event| &event.calls).copied().collect());
    name(&mut functions, &variables, script);
    Ok(Some(Script {
        variables,
        functions,
        initial: script.initial.clone(),
        events,
        sent: script.sent.clone(),
        received: script.received.clone(),
        names: script.names.clone(),
        shared: Shared::default(),
        unused_structs: script.unused_structs.clone(),
        structs_from_stage: script.structs_from_stage.clone(),
        statement_calls: script.statement_calls.clone(),
    }))
}

/// The variables or lists that a place consists of, and whether it is an item of these.
type Given = (Vec<VarId>, bool);

struct Instances<'a> {
    script: &'a Script,
    variables: Vec<Variable>,
    /// Where each one is in the script, and what it is once it is finished.
    functions: Vec<(usize, Option<Function>)>,
    /// By position in the script and by what the function uses.
    known: BTreeMap<(usize, Vec<Given>), usize>,
    /// Where the call is that needs too many.
    too_many: Option<Span>,
}

impl Instances<'_> {
    /// The version of a function for these places. `call` is where the script needs it.
    fn instance(&mut self, original: usize, given: Vec<Given>, call: Span) -> usize {
        if let Some(id) = self.known.get(&(original, given.clone())) {
            return *id;
        }
        let id = self.functions.len();
        // Known before its body is looked at, which can have a call to itself.
        self.known.insert((original, given.clone()), id);
        let mut function = self.script.functions[original].clone();
        if id >= MAX_INSTANCES + self.script.functions.len() {
            self.too_many.get_or_insert(call);
            self.functions.push((original, Some(function)));
            return id;
        }
        self.functions.push((original, None));
        let is_only = function.places.is_empty();
        let mut filled = Filled::default();
        let mut params = Vec::new();
        let mut before = 0;
        for (place, (parts, is_item)) in function.places.iter_mut().zip(given) {
            params.extend(function.params.drain(..place.position - before));
            before = place.position;
            // The number of the item is one more parameter, with the name of what it stands for.
            let item = is_item.then_some(params.len());
            if is_item {
                let name = &self.script.variables[place.parts[0].0].name;
                params.push((name.split('.').next().unwrap_or(name).to_owned(), Type::Num));
                filled.added.push(place.position);
            }
            for (placeholder, part) in place.parts.iter().zip(&parts) {
                filled.variables.insert(*placeholder, (*part, item));
            }
            place.parts = parts;
        }
        params.append(&mut function.params);
        function.params = params;
        for (index, variable) in self.script.variables.iter().enumerate() {
            if variable.scope != Scope::Function(FunctionId(original)) {
                continue;
            }
            let own = Variable { scope: Scope::Function(FunctionId(id)), ..variable.clone() };
            if is_only {
                self.variables[index] = own;
            } else {
                filled.variables.insert(VarId(index), (VarId(self.variables.len()), None));
                self.variables.push(own);
            }
        }
        if let FunctionBody::Block { statements, .. } = &mut function.body {
            // In a function of the stage, the call that led to it is the one in this script.
            let call = if self.script.functions[original].is_own() && is_only { None } else { Some(call) };
            function.calls = self.fill(statements, filled, call);
        } else {
            let mut fill = Fill { instances: self, filled, calls: BTreeSet::new(), call: None };
            if let FunctionBody::Binding(hook) = &mut function.body {
                each_in_hook(hook, &mut fill);
            }
            function.calls = fill.calls;
        }
        self.functions[id].1 = Some(function);
        id
    }

    /// Replaces placeholders, and returns the functions that are called.
    fn fill(&mut self, statements: &mut [Stmt], filled: Filled, call: Option<Span>) -> BTreeSet<usize> {
        let mut fill = Fill { instances: self, filled, calls: BTreeSet::new(), call };
        each_statement(statements, &mut fill);
        fill.calls
    }
}

fn mark_used(functions: &mut [Function], mut waiting: Vec<usize>) {
    functions.iter_mut().for_each(|function| function.used = false);
    while let Some(index) = waiting.pop() {
        if !std::mem::replace(&mut functions[index].used, true) {
            waiting.extend(&functions[index].calls);
        }
    }
}

/// Adds the places to the names of functions with several versions, as in `weakest (enemies)`.
fn name(functions: &mut [Function], variables: &[Variable], script: &Script) {
    let mut count: BTreeMap<(usize, bool, bool), usize> = BTreeMap::new();
    let key = |function: &Function| (function.span.start, function.from_stage, function.in_library);
    for function in functions.iter().filter(|function| function.used && !function.places.is_empty()) {
        *count.entry(key(function)).or_default() += 1;
    }
    for function in functions {
        if count.get(&key(function)).is_none_or(|count| *count < 2) || function.places.is_empty() {
            continue;
        }
        // The ones for lists of lists exist for several types.
        let same = |other: &&Function| key(other) == key(function) && other.signature == function.signature;
        let original = script.functions.iter().find(same).expect("it was made from this");
        let name = |(placeholder, given): (&Place, &Place)| {
            // Without the field, if it is a struct.
            let (placeholder, given) = (placeholder.parts[0], given.parts[0]);
            let (placeholder, given) = (&script.variables[placeholder.0].name, &variables[given.0].name);
            let path = placeholder.find('.').map_or("", |dot| &placeholder[dot..]);
            given.strip_suffix(path).unwrap_or(given).to_owned()
        };
        let names: Vec<String> = original.places.iter().zip(&function.places).map(name).collect();
        function.instance = format!(" ({})", names.join(", "));
    }
}

/// Something that goes through code and changes it. What is inside something comes before it.
pub trait Change {
    fn variable(&mut self, _: &mut VarId) {}
    fn call(&mut self, call: &mut Call);
    fn statement(&mut self, _: &mut Stmt) {}
    fn expr(&mut self, _: &mut Expr) {}
    fn value(&mut self, _: &mut StructValue) {}
}

/// What stands for what in one version of a function.
#[derive(Default)]
struct Filled {
    /// What to use instead of a variable or list. For an item, also the parameter with its number.
    variables: BTreeMap<VarId, (VarId, Option<usize>)>,
    /// Where these parameters are added: how many of the original ones come before each.
    added: Vec<usize>,
}

impl Filled {
    /// The item that a variable stands for.
    fn item(&self, id: VarId) -> Option<(VarId, Expr)> {
        let (list, param) = self.variables.get(&id)?;
        param.map(|param| (*list, Expr::Param(param)))
    }

    /// The same for all parts of something.
    fn items(&self, ids: &[VarId]) -> Option<(Vec<VarId>, Expr)> {
        let (_, index) = self.item(*ids.first()?)?;
        Some((ids.iter().map(|id| self.variables[id].0).collect(), index))
    }

    /// The new position of a parameter.
    fn param(&self, index: usize) -> usize {
        index + self.added.iter().filter(|position| **position <= index).count()
    }
}

struct Fill<'a, 'b> {
    instances: &'a mut Instances<'b>,
    filled: Filled,
    calls: BTreeSet<usize>,
    /// The call in the script that led here. If it is missing, this is the script itself.
    call: Option<Span>,
}

impl Change for Fill<'_, '_> {
    fn variable(&mut self, id: &mut VarId) {
        // Items need more than another variable, so whatever this is in changes too.
        if let Some((filled, None)) = self.filled.variables.get(id) {
            *id = *filled;
        }
    }

    fn call(&mut self, call: &mut Call) {
        let mut added = 0;
        for place in &mut call.places {
            place.position += added;
            if let Some((lists, index)) = self.filled.items(&place.parts) {
                // The function passes on an item that it was given.
                call.args.insert(place.position, Operand::One(index));
                (place.parts, place.is_item) = (lists, true);
                added += 1;
            }
        }
        let given = call.places.iter().map(|place| (place.parts.clone(), place.is_item)).collect();
        let span = self.call.unwrap_or(call.span);
        let id = self.instances.instance(call.function.0, given, span);
        call.function = FunctionId(id);
        self.calls.insert(id);
    }

    fn statement(&mut self, statement: &mut Stmt) {
        let nothing = Stmt::Break;
        *statement = match std::mem::replace(statement, nothing) {
            Stmt::Set(ids, value, field) => match self.filled.items(&ids) {
                Some((lists, index)) => Stmt::Replace(lists, index, value),
                None => Stmt::Set(ids, value, field),
            },
            Stmt::Change(id, value, field) => match self.filled.item(id) {
                Some((list, index)) => Stmt::Update(list, index, BinaryOp::Add, value),
                None => Stmt::Change(id, value, field),
            },
            other => other,
        };
    }

    fn expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Param(index) => *index = self.filled.param(*index),
            Expr::Variable(id) => {
                if let Some((list, index)) = self.filled.item(*id) {
                    *expr = Expr::Item(list, Box::new(index));
                }
            }
            _ => {}
        }
    }

    fn value(&mut self, value: &mut StructValue) {
        match value {
            StructValue::Params(range) => {
                let start = self.filled.param(range.start);
                *range = start..start + range.len();
            }
            StructValue::Variables(ids) => {
                if let Some((lists, index)) = self.filled.items(ids) {
                    *value = StructValue::Item(lists, Box::new(index));
                }
            }
            _ => {}
        }
    }
}

pub fn each_statement(statements: &mut [Stmt], change: &mut impl Change) {
    for statement in statements {
        in_statement(statement, change);
    }
}

fn in_statement(statement: &mut Stmt, change: &mut impl Change) {
    match statement {
        Stmt::Set(ids, value, _) | Stmt::Add(ids, value) => {
            ids.iter_mut().for_each(|id| change.variable(id));
            in_operand(value, change);
        }
        Stmt::Store(stored) => {
            for Stored { ids, value } in stored {
                ids.iter_mut().for_each(|id| change.variable(id));
                match value {
                    Source::Value(value) => in_operand(value, change),
                    Source::Items(items) => items.iter_mut().for_each(|item| in_operand(item, change)),
                    Source::List(lists) => lists.iter_mut().for_each(|id| change.variable(id)),
                }
            }
        }
        Stmt::Change(id, value, _) => {
            change.variable(id);
            in_expr(value, change);
        }
        Stmt::Fill(ids, items) => {
            ids.iter_mut().for_each(|id| change.variable(id));
            items.iter_mut().for_each(|item| in_operand(item, change));
        }
        Stmt::Insert(ids, index, value) | Stmt::Replace(ids, index, value) => {
            ids.iter_mut().for_each(|id| change.variable(id));
            in_expr(index, change);
            in_operand(value, change);
        }
        Stmt::Update(id, index, _, value) => {
            change.variable(id);
            in_expr(index, change);
            in_expr(value, change);
        }
        Stmt::Remove(ids, index) => {
            ids.iter_mut().for_each(|id| change.variable(id));
            in_expr(index, change);
        }
        Stmt::Show(ids, _) => ids.iter_mut().for_each(|id| change.variable(id)),
        Stmt::Send { values, call, .. } => {
            values.iter_mut().for_each(|value| in_operand(value, change));
            in_call(call, change);
        }
        Stmt::Call(call) => in_call(call, change),
        Stmt::Hook(hook) => each_in_hook(hook, change),
        Stmt::Break | Stmt::Continue | Stmt::Return(None) => {}
        Stmt::Return(Some(value)) => in_operand(value, change),
        Stmt::If(condition, body, otherwise) => {
            in_expr(condition, change);
            each_statement(body, change);
            each_statement(otherwise, change);
        }
        Stmt::While(condition, body) => {
            in_expr(condition, change);
            each_statement(body, change);
        }
        Stmt::Repeat(count, body) => {
            in_expr(count, change);
            each_statement(body, change);
        }
        Stmt::WaitUntil(condition) => in_expr(condition, change),
        Stmt::For { start, condition, step, body, .. } => {
            in_statement(start, change);
            in_expr(condition, change);
            in_statement(step, change);
            each_statement(body, change);
        }
    }
    change.statement(statement);
}

fn in_call(call: &mut Call, change: &mut impl Change) {
    each_statement(&mut call.before, change);
    call.args.iter_mut().for_each(|arg| in_operand(arg, change));
    call.places.iter_mut().flat_map(|place| &mut place.parts).for_each(|id| change.variable(id));
    change.call(call);
}

pub fn each_in_hook(hook: &mut Hook, change: &mut impl Change) {
    hook.slots.iter_mut().for_each(|slot| in_expr(&mut slot.value, change));
}

fn in_operand(operand: &mut Operand, change: &mut impl Change) {
    match operand {
        Operand::One(expr) => in_expr(expr, change),
        Operand::Struct(value) => in_struct(value, change),
    }
}

fn in_struct(value: &mut StructValue, change: &mut impl Change) {
    match value {
        StructValue::Variables(ids) => ids.iter_mut().for_each(|id| change.variable(id)),
        StructValue::Params(_) => {}
        StructValue::Item(lists, index) => {
            lists.iter_mut().for_each(|id| change.variable(id));
            in_expr(index, change);
        }
        StructValue::New(fields, _) => fields.iter_mut().for_each(|field| in_operand(field, change)),
        StructValue::Call(call) => in_call(call, change),
        StructValue::Part(value, _) => in_struct(value, change),
        StructValue::After(statements, value) => {
            each_statement(statements, change);
            in_struct(value, change);
        }
    }
    change.value(value);
}

fn in_expr(expr: &mut Expr, change: &mut impl Change) {
    match expr {
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) | Expr::Param(_) => {}
        Expr::Variable(id) | Expr::Length(id) => change.variable(id),
        Expr::Call(call) => in_call(call, change),
        Expr::Hook(hook) => each_in_hook(hook, change),
        Expr::Item(id, value) => {
            change.variable(id);
            in_expr(value, change);
        }
        Expr::Negate(value)
        | Expr::Not(value)
        | Expr::IsNum(value)
        | Expr::PlaceInAlphabet(value)
        | Expr::Letter(_, value) => in_expr(value, change),
        Expr::Contains(lists, value, _) | Expr::IndexOf(lists, value, _) => {
            lists.iter_mut().for_each(|id| change.variable(id));
            in_operand(value, change);
        }
        Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::SameText(left, right) => {
            in_expr(left, change);
            in_expr(right, change);
        }
        Expr::SameStruct(left, right, _) => {
            in_struct(left, change);
            in_struct(right, change);
        }
        Expr::Part(value, _) | Expr::StructText(value, _) => in_struct(value, change),
        Expr::Cell(ends, row, column) => {
            change.variable(ends);
            in_expr(row, change);
            in_expr(column, change);
        }
        Expr::RowLength(ends, row) => {
            change.variable(ends);
            in_expr(row, change);
        }
        Expr::After(statements, value) => {
            each_statement(statements, change);
            in_expr(value, change);
        }
    }
    change.expr(expr);
}

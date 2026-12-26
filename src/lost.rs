//! Finds changes to copies of structs that nothing uses.
//!
//! `let e = enemies[0]; e.hp -= 1;` does not change the enemy, which is easy to forget. A change like this is only
//! reported if nothing can read the field after it, so that the change certainly does nothing.
//!
//! `let e = enemies[0]; e.hp -= 5; if (e.hp <= 0) { ... }` is most likely the same mistake, but the change does something
//! there. It could also be meant to look ahead, as in `let next = pos; next.x += 5; if (next.x > 240) { ... }`. This is
//! only reported if nothing in the project changes that field of the original, which then never gets the new value.

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostics::Span;
use crate::hints::{given, own_reads};
use crate::sema::{
    Expr, Function, FunctionBody, FunctionId, Operand, Piece, SHOW_FUNCTIONS, Scope, Script, Source, Stmt,
    Stored, StructValue, VarId,
};

#[derive(Debug)]
pub struct LostChange {
    /// The variable with the copy.
    pub copy: String,
    pub original: Original,
    /// The field that is changed.
    pub span: Span,
    /// If something reads the change, the name of the variable or list for the same field of the original. The change is
    /// only lost if no other script changes that one.
    pub read: Option<String>,
}

/// What a struct was copied from, as in the script.
#[derive(Debug, Clone, PartialEq)]
pub enum Original {
    /// A variable or item, or a field of one. The number of an item is left out, as in `enemies[...].pos`.
    Place(String),
    /// An item of this list, which a loop goes through.
    Looped(String),
    /// A parameter or a field of one, which cannot be changed.
    Param(String),
    /// Whatever this function gives a copy of, and what that is.
    Function(String, Returned),
}

/// What a function returns a copy of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Returned {
    /// An item of a list, or a field of one.
    Item,
    /// A variable or parameter, or a field of one.
    Variable,
}

/// The variables that could still be read.
type Live = BTreeSet<VarId>;

pub fn changes(script: &Script) -> Vec<LostChange> {
    let mut found = Vec::new();
    let returned = returned_copies(script);
    let changed = changed(script);
    let functions = script.functions.iter().filter_map(|function| match &function.body {
        // The ones of the stage are looked at with its own script.
        FunctionBody::Block { statements, .. } if !function.from_stage => Some((statements, Some(function))),
        _ => None,
    });
    for (statements, function) in functions.chain(script.events.iter().map(|event| (&event.body, None))) {
        let mut unused = Some(BTreeSet::new());
        live_before(statements, Live::new(), &Live::new(), &mut unused);
        let mut finder = Finder {
            script,
            function,
            returned: &returned,
            changed: &changed,
            unused: unused.unwrap_or_default(),
            only_checked: only_checked(script, statements),
            copies: BTreeMap::new(),
            count: 0,
            around: 0,
            loops: 0,
            found,
        };
        finder.statements(statements);
        found = finder.found;
    }
    found.sort_by_key(|change| change.span.start);
    found
}

/// The names of the stage's variables and lists that this script changes, apart from adding and removing items.
pub fn changes_of_shared(script: &Script, is_stage: bool) -> BTreeSet<String> {
    let shared = if is_stage { Scope::TopLevel } else { Scope::Stage };
    let changed = changed(script).into_iter().map(|id| &script.variables[id.0]);
    changed.filter(|variable| variable.scope == shared).map(|variable| variable.name.clone()).collect()
}

/// The variables that a script changes, and the lists whose items it changes.
fn changed(script: &Script) -> BTreeSet<VarId> {
    let mut changed = BTreeSet::new();
    let functions = script.functions.iter().filter_map(|function| match &function.body {
        FunctionBody::Block { statements, .. } => Some(statements),
        FunctionBody::Binding(_) => None,
    });
    for statements in functions.chain(script.events.iter().map(|event| &event.body)) {
        let mut all = Vec::new();
        each_inside(statements, &mut all);
        for statement in all {
            match statement {
                Stmt::Set(ids, ..) | Stmt::Replace(ids, ..) => changed.extend(ids),
                Stmt::Store(stored) => changed.extend(stored.iter().flat_map(|stored| &stored.ids)),
                Stmt::Change(id, ..) | Stmt::Update(id, ..) => {
                    changed.insert(*id);
                }
                Stmt::Call(call) => changed.extend(given(call)),
                _ => {}
            }
            values(statement).into_iter().for_each(|value| given_inside(value, &mut changed));
        }
    }
    changed
}

/// The variables and lists that these statements change in any way themselves, and not through a function.
pub fn written(statements: &[Stmt]) -> BTreeSet<VarId> {
    let mut all = Vec::new();
    each_inside(statements, &mut all);
    let mut written = BTreeSet::new();
    for statement in all {
        match statement {
            Stmt::Set(ids, ..)
            | Stmt::Fill(ids, _)
            | Stmt::Add(ids, _)
            | Stmt::Insert(ids, ..)
            | Stmt::Replace(ids, ..)
            | Stmt::Remove(ids, _) => written.extend(ids),
            Stmt::Store(stored) => written.extend(stored.iter().flat_map(|stored| &stored.ids)),
            Stmt::Change(id, ..) | Stmt::Update(id, ..) => {
                written.insert(*id);
            }
            _ => {}
        }
    }
    written
}

/// The fields that these statements change once, and otherwise only read to check or show them.
fn only_checked(script: &Script, statements: &[Stmt]) -> BTreeSet<VarId> {
    let mut all = Vec::new();
    each_inside(statements, &mut all);
    let mut checked = BTreeSet::new();
    let mut others = BTreeSet::new();
    let mut changes: BTreeMap<VarId, usize> = BTreeMap::new();
    for statement in all {
        let mut read = BTreeSet::new();
        for value in values(statement) {
            own_reads(value, &mut read);
            given_inside(value, &mut others);
        }
        match statement {
            Stmt::If(..) | Stmt::While(..) | Stmt::For { .. } | Stmt::Repeat(..) => {
                checked.append(&mut read);
                continue;
            }
            Stmt::Call(call) => {
                others.extend(given(call));
                let function = &script.functions[call.function.0];
                if function.in_library && SHOW_FUNCTIONS.contains(&function.name.as_str()) {
                    continue;
                }
            }
            // It can be worked out from what it was.
            Stmt::Set(ids, _, Some(_)) => ids.iter().for_each(|id| {
                *changes.entry(*id).or_default() += 1;
                read.remove(id);
            }),
            Stmt::Change(id, ..) => *changes.entry(*id).or_default() += 1,
            Stmt::Store(stored) => {
                for Stored { value, .. } in stored {
                    if let Source::List(lists) = value {
                        others.extend(lists);
                    }
                }
            }
            _ => {}
        }
        others.append(&mut read);
    }
    checked.retain(|id| !others.contains(id) && changes.get(id) == Some(&1));
    checked
}

/// For each function, what it returns a copy of. Nothing if it always returns something new, such as a copy that it has
/// changed.
fn returned_copies(script: &Script) -> Vec<Option<Returned>> {
    let mut known: Vec<Option<Returned>> = Vec::new();
    for (index, function) in script.functions.iter().enumerate() {
        let mut statements: Vec<&Stmt> = Vec::new();
        if let FunctionBody::Block { statements: body, .. } = &function.body
            && function.returns_struct()
        {
            each_inside(body, &mut statements);
        }
        let mut changed = BTreeSet::new();
        for statement in &statements {
            match statement {
                Stmt::Set(ids, _, Some(_)) => changed.extend(ids),
                Stmt::Change(id, ..) => {
                    changed.insert(*id);
                }
                _ => {}
            }
            // Other functions could change these.
            values(statement).into_iter().for_each(|value| given_inside(value, &mut changed));
            if let Stmt::Call(call) = statement {
                changed.extend(given(call));
            }
        }
        // The variables of the function that are copies themselves. One can be a copy of another that is found later.
        let mut copies: BTreeMap<VarId, Returned> = BTreeMap::new();
        loop {
            let before = copies.len();
            for statement in &statements {
                if let Stmt::Set(ids, Operand::Struct(value), None) = statement
                    && let Some(returned) = copied(script, index, value, &known, &copies)
                    && ids.iter().all(|id| !changed.contains(id))
                {
                    ids.iter().for_each(|id| {
                        copies.entry(*id).or_insert(returned);
                    });
                }
            }
            if copies.len() == before {
                break;
            }
        }
        let returned = statements.iter().find_map(|statement| match statement {
            Stmt::Return(Some(Operand::Struct(value))) => copied(script, index, value, &known, &copies),
            _ => None,
        });
        known.push(returned);
    }
    known
}

/// What a value in a function is a copy of, if it is one.
fn copied(
    script: &Script,
    function: usize,
    value: &StructValue,
    known: &[Option<Returned>],
    copies: &BTreeMap<VarId, Returned>,
) -> Option<Returned> {
    let is_own = |id: &VarId| script.variables[id.0].scope == Scope::Function(FunctionId(function));
    match value {
        StructValue::Variables(ids) if is_own(&ids[0]) => copies.get(&ids[0]).copied(),
        StructValue::Variables(_) | StructValue::Params(_) => Some(Returned::Variable),
        StructValue::Item(lists, _) if is_own(&lists[0]) => None,
        StructValue::Item(..) => Some(Returned::Item),
        // Missing for the function itself, which returns the same as its other calls.
        StructValue::Call(call) => known.get(call.function.0).copied().flatten(),
        StructValue::Part(value, _) => copied(script, function, value, known, copies),
        StructValue::New(..) | StructValue::After(..) | StructValue::Choose(..) => None,
    }
}

/// Adds these statements and the ones in them.
fn each_inside<'a>(statements: &'a [Stmt], all: &mut Vec<&'a Stmt>) {
    for statement in statements {
        all.push(statement);
        match statement {
            Stmt::If(_, body, otherwise) => {
                each_inside(body, all);
                each_inside(otherwise, all);
            }
            Stmt::While(_, body) | Stmt::Repeat(_, body) => each_inside(body, all),
            Stmt::For { start, step, body, .. } => {
                each_inside(std::slice::from_ref(&**start), all);
                each_inside(body, all);
                each_inside(std::slice::from_ref(&**step), all);
            }
            _ => {}
        }
    }
}

/// The values that a statement works out itself, without the statements in it.
fn values(statement: &Stmt) -> Vec<Piece<'_>> {
    match statement {
        Stmt::Set(_, value, _) | Stmt::Add(_, value) | Stmt::Return(Some(value)) => vec![value.into()],
        Stmt::Store(stored) => {
            let values = stored.iter().flat_map(|stored| match &stored.value {
                Source::Value(value) => std::slice::from_ref(value),
                Source::Items(items) => items,
                Source::List(_) => &[],
            });
            values.map(Piece::from).collect()
        }
        Stmt::Change(_, value, _)
        | Stmt::Remove(_, value)
        | Stmt::If(value, ..)
        | Stmt::While(value, _)
        | Stmt::Repeat(value, _)
        | Stmt::For { condition: value, .. }
        | Stmt::Print(value)
        | Stmt::Fail(Some(value), _)
        | Stmt::WaitUntil(value) => vec![value.into()],
        Stmt::Fill(_, items) => items.iter().map(Piece::from).collect(),
        Stmt::Insert(_, index, value) | Stmt::Replace(_, index, value) => vec![index.into(), value.into()],
        Stmt::Update(_, index, _, value) => vec![index.into(), value.into()],
        Stmt::Call(call) => call.pieces(),
        Stmt::Send { values, .. } => values.iter().map(Piece::from).collect(),
        Stmt::Hook(hook) => hook.slots.iter().map(|slot| Piece::One(&slot.value)).collect(),
        Stmt::Show(..)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Return(None)
        | Stmt::Fail(None, _)
        | Stmt::At(_) => Vec::new(),
    }
}

/// Adds the variables and lists that functions in a value get to use directly.
fn given_inside(value: Piece, all: &mut BTreeSet<VarId>) {
    if let Piece::One(Expr::Call(call)) | Piece::Struct(StructValue::Call(call)) | Piece::Call(call) = value {
        all.extend(given(call));
    }
    value.inside().into_iter().for_each(|part| given_inside(part, all));
}

/// What can be read from the start of these statements on, if `live` is that for their end, and `jump` for after a
/// `break` or `continue`. Adds where the changes of fields start that nothing reads to `unused`, if there is one.
fn live_before(
    statements: &[Stmt],
    mut live: Live,
    jump: &Live,
    unused: &mut Option<BTreeSet<usize>>,
) -> Live {
    let changes = |live: &Live, ids: &[VarId], field: &Option<Span>, unused: &mut Option<BTreeSet<usize>>| {
        if let (Some(span), Some(unused)) = (field, unused)
            && !ids.iter().any(|id| live.contains(id))
        {
            unused.insert(span.start);
        }
    };
    for statement in statements.iter().rev() {
        match statement {
            Stmt::Set(ids, value, field) => {
                changes(&live, ids, field, unused);
                if field.is_none() {
                    ids.iter().for_each(|id| {
                        live.remove(id);
                    });
                }
                own_reads(value.into(), &mut live);
            }
            Stmt::Store(stored) => {
                for id in stored.iter().flat_map(|stored| &stored.ids) {
                    live.remove(id);
                }
                for Stored { value, .. } in stored {
                    match value {
                        Source::Value(value) => own_reads(value.into(), &mut live),
                        Source::Items(items) => {
                            items.iter().for_each(|item| own_reads(item.into(), &mut live));
                        }
                        Source::List(lists) => live.extend(lists),
                    }
                }
            }
            Stmt::Change(id, value, field) => {
                changes(&live, &[*id], field, unused);
                own_reads(value.into(), &mut live);
            }
            Stmt::Fill(_, items) => items.iter().for_each(|item| own_reads(item.into(), &mut live)),
            Stmt::Add(_, value) => own_reads(value.into(), &mut live),
            Stmt::Insert(_, index, value) | Stmt::Replace(_, index, value) => {
                own_reads(index.into(), &mut live);
                own_reads(value.into(), &mut live);
            }
            Stmt::Update(_, index, _, value) => {
                own_reads(index.into(), &mut live);
                own_reads(value.into(), &mut live);
            }
            Stmt::Remove(_, value)
            | Stmt::WaitUntil(value)
            | Stmt::Print(value)
            | Stmt::Fail(Some(value), _) => own_reads(value.into(), &mut live),
            Stmt::Call(call) => {
                live.extend(given(call));
                call.pieces().into_iter().for_each(|piece| own_reads(piece, &mut live));
            }
            Stmt::Send { values, .. } => {
                values.iter().for_each(|value| own_reads(value.into(), &mut live));
            }
            Stmt::Hook(hook) => {
                hook.slots.iter().for_each(|slot| own_reads(Piece::One(&slot.value), &mut live));
            }
            // Other scripts can read these too, so no change to them is ever lost.
            Stmt::Show(..) | Stmt::Fail(None, _) | Stmt::At(_) => {}
            Stmt::Break | Stmt::Continue => live = jump.clone(),
            Stmt::Return(value) => {
                live.clear();
                if let Some(value) = value {
                    own_reads(value.into(), &mut live);
                }
            }
            Stmt::If(condition, body, otherwise) => {
                let mut either = live_before(body, live.clone(), jump, unused);
                live = live_before(otherwise, live, jump, unused);
                live.append(&mut either);
                own_reads(condition.into(), &mut live);
            }
            Stmt::While(condition, body) => {
                own_reads(condition.into(), &mut live);
                live = live_in_loop(body, &[], live, unused);
            }
            Stmt::Repeat(count, body) => {
                live = live_in_loop(body, &[], live, unused);
                own_reads(count.into(), &mut live);
            }
            Stmt::For { start, condition, step, body, .. } => {
                own_reads(condition.into(), &mut live);
                live = live_in_loop(body, std::slice::from_ref(&**step), live, unused);
                live = live_before(std::slice::from_ref(&**start), live, jump, unused);
            }
        }
    }
    live
}

/// The same for the start of each round of a loop. `live` is what its condition and the code after it read.
fn live_in_loop(body: &[Stmt], step: &[Stmt], mut live: Live, unused: &mut Option<BTreeSet<usize>>) -> Live {
    // Whatever a round reads before setting it can come from the round before. This does not look at what is lost, which
    // would take forever for loops deep inside each other.
    let nothing = Live::new();
    live.append(&mut live_before(step, Live::new(), &nothing, &mut None));
    live.append(&mut live_before(body, Live::new(), &nothing, &mut None));
    if unused.is_some() {
        let at_step = live_before(step, live.clone(), &nothing, unused);
        live_before(body, at_step, &live, unused);
    }
    live
}

/// Goes through the statements in order, to find out what the variables are copies of.
struct Finder<'a> {
    script: &'a Script,
    /// The function that the statements are in.
    function: Option<&'a Function>,
    /// For each function of the script, what it returns a copy of.
    returned: &'a [Option<Returned>],
    /// What the script changes.
    changed: &'a BTreeSet<VarId>,
    /// Where the changes start that nothing reads.
    unused: BTreeSet<usize>,
    /// The fields that are changed once, and otherwise only checked or shown.
    only_checked: BTreeSet<VarId>,
    copies: BTreeMap<VarId, Copied>,
    /// How many copies there are so far.
    count: usize,
    /// The loop around the current statement, by number. 0 is none.
    around: usize,
    /// How many loops there are so far.
    loops: usize,
    found: Vec<LostChange>,
}

/// A variable, or the part of one, that is a copy.
#[derive(Debug, Clone)]
struct Copied {
    /// The number of the copy, which all of its parts have in common.
    number: usize,
    original: Original,
    /// The same part of the original, if that is a variable or list.
    from: Option<VarId>,
    /// The loop that this happens in.
    around: usize,
}

impl Finder<'_> {
    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            match statement {
                Stmt::Set(ids, Operand::Struct(value), None) => {
                    self.set(ids, self.original(ids[0], value), &sources(value));
                }
                Stmt::Store(stored) => self.store(stored),
                Stmt::Set(ids, _, Some(field)) => self.change(ids[0], *field),
                Stmt::Change(id, _, Some(field)) => self.change(*id, *field),
                Stmt::If(_, body, otherwise) => {
                    self.statements(body);
                    self.statements(otherwise);
                }
                Stmt::While(_, body) | Stmt::Repeat(_, body) => self.repeated(&[body]),
                Stmt::For { start, step, body, .. } => {
                    self.statements(std::slice::from_ref(&**start));
                    self.repeated(&[body, std::slice::from_ref(&**step)]);
                }
                _ => {}
            }
        }
    }

    /// What a loop runs in every round.
    fn repeated(&mut self, parts: &[&[Stmt]]) {
        self.loops += 1;
        let outside = std::mem::replace(&mut self.around, self.loops);
        parts.iter().for_each(|part| self.statements(part));
        self.around = outside;
    }

    /// What a variable with this first part is a copy of, if it gets this value.
    fn original(&self, id: VarId, value: &StructValue) -> Option<Original> {
        if let StructValue::Variables(from) | StructValue::Item(from, _) = value
            && self.script.variables[from[0].0].name.contains(' ')
        {
            // The script has no name for this, so it cannot be the one that was meant.
            return None;
        }
        let first = &self.script.variables[id.0];
        // Without the name of the variable, as in `.pos.x`.
        let path = &first.name[root(&first.name).len()..];
        let place = |id: &VarId| self.script.variables[id.0].name.strip_suffix(path);
        match value {
            StructValue::Variables(from) => place(&from[0]).map(|name| Original::Place(name.into())),
            StructValue::Item(lists, index) => place(&lists[0]).map(|name| {
                // See `sema::loops`.
                let counter = format!("{} number", root(&first.name));
                if matches!(&**index, Expr::Variable(id) if self.script.variables[id.0].name == counter) {
                    return Original::Looped(name.into());
                }
                let list = root(name);
                let index = if matches!(**index, Expr::Cell(..)) { "[...][...]" } else { "[...]" };
                Original::Place(format!("{list}{index}{}", &name[list.len()..]))
            }),
            StructValue::Params(range) => self
                .function
                .and_then(|function| function.params[range.start].0.strip_suffix(path))
                .map(|name| Original::Param(name.into())),
            StructValue::Call(call) => {
                let FunctionId(function) = call.function;
                let name = &self.script.functions[function].name;
                self.returned[function].map(|returned| Original::Function(name.clone(), returned))
            }
            StructValue::Part(value, _) => match self.original(id, value)? {
                original @ Original::Function(..) => Some(original),
                _ => None,
            },
            StructValue::New(..) | StructValue::After(..) | StructValue::Choose(..) => None,
        }
    }

    /// The same as `set`, for a struct with lists in it. It is only a copy if all of its parts are from the same one.
    fn store(&mut self, stored: &[Stored]) {
        let originals = stored.iter().map(|Stored { ids, value }| match value {
            Source::Value(Operand::One(Expr::Variable(id))) => {
                self.original(ids[0], &StructValue::Variables(vec![*id]))
            }
            Source::Value(Operand::Struct(value)) => self.original(ids[0], value),
            Source::List(lists) => self.original(ids[0], &StructValue::Variables(lists.clone())),
            Source::Value(_) | Source::Items(_) => None,
        });
        let originals: Option<Vec<Original>> = originals.collect();
        let original = originals.filter(|all| all.iter().all(|other| *other == all[0]));
        let ids: Vec<VarId> = stored.iter().flat_map(|stored| &stored.ids).copied().collect();
        let from = stored.iter().flat_map(|Stored { ids, value }| match value {
            Source::Value(Operand::One(Expr::Variable(id))) => vec![Some(*id)],
            Source::Value(Operand::Struct(value)) if !sources(value).is_empty() => sources(value),
            Source::List(lists) => lists.iter().copied().map(Some).collect(),
            Source::Value(_) | Source::Items(_) => vec![None; ids.len()],
        });
        let from: Vec<Option<VarId>> = from.collect();
        self.set(&ids, original.map(|all| all[0].clone()), &from);
    }

    /// Remembers what a variable is a copy of, if it is one. `from` has the parts of the original, if they are known.
    fn set(&mut self, ids: &[VarId], original: Option<Original>, from: &[Option<VarId>]) {
        // Other scripts and functions could read the others.
        if !matches!(self.script.variables[ids[0].0].scope, Scope::Event(_) | Scope::Function(_)) {
            return;
        }
        self.count += 1;
        for (index, id) in ids.iter().enumerate() {
            let Some(original) = original.clone() else {
                self.copies.remove(id);
                continue;
            };
            let from = from.get(index).copied().flatten();
            self.copies.insert(*id, Copied { number: self.count, original, from, around: self.around });
        }
    }

    fn change(&mut self, id: VarId, field: Span) {
        let Some(Copied { number, original, from, around }) = self.copies.get(&id).cloned() else { return };
        let mut read = None;
        if !self.unused.contains(&field.start) {
            // In a loop, this could count something, starting from the original.
            if !self.only_checked.contains(&id) || around != self.around {
                return;
            }
            let Some(from) = from.filter(|from| !self.changed.contains(from)) else { return };
            let from = &self.script.variables[from.0];
            // Others are gone soon, or stand for something that is changed elsewhere.
            if !matches!(from.scope, Scope::Stage | Scope::TopLevel) {
                return;
            }
            read = Some(from.name.clone());
        }
        // Once for each copy is enough.
        self.copies.retain(|_, other| other.number != number);
        let copy = root(&self.script.variables[id.0].name).to_owned();
        self.found.push(LostChange { copy, original, span: field, read });
    }
}

/// The variables or lists that each part of a struct comes from, if they are known.
fn sources(value: &StructValue) -> Vec<Option<VarId>> {
    match value {
        StructValue::Variables(ids) | StructValue::Item(ids, _) => ids.iter().copied().map(Some).collect(),
        _ => Vec::new(),
    }
}

/// The variable or list that a value such as `player.pos.x` belongs to.
fn root(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

//! Finds changes to copies of structs that nothing uses.
//!
//! `let e = enemies[0]; e.hp -= 1;` does not change the enemy, which is easy to forget. A change like this is only
//! reported if nothing can read the field after it, so that the change certainly does nothing.

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostics::Span;
use crate::hints::{given, own_reads};
use crate::sema::{
    Expr, Function, FunctionBody, Operand, Piece, Scope, Script, Source, Stmt, Stored, StructValue, VarId,
};

#[derive(Debug)]
pub struct LostChange {
    /// The variable with the copy.
    pub copy: String,
    pub original: Original,
    /// The field that is changed.
    pub span: Span,
}

/// What a struct was copied from, as in the script.
#[derive(Debug, Clone, PartialEq)]
pub enum Original {
    /// A variable or item, or a field of one. The number of an item is left out, as in `enemies[...].pos`.
    Place(String),
    /// A parameter or a field of one, which cannot be changed.
    Param(String),
}

/// The variables that could still be read.
type Live = BTreeSet<VarId>;

pub fn changes(script: &Script) -> Vec<LostChange> {
    let mut found = Vec::new();
    let functions = script.functions.iter().filter_map(|function| match &function.body {
        // The ones of the stage are looked at with its own script.
        FunctionBody::Block { statements, .. } if !function.from_stage => Some((statements, Some(function))),
        _ => None,
    });
    for (statements, function) in functions.chain(script.events.iter().map(|event| (&event.body, None))) {
        let mut unused = Some(BTreeSet::new());
        live_before(statements, Live::new(), &Live::new(), &mut unused);
        let unused = unused.unwrap_or_default();
        if !unused.is_empty() {
            let mut finder = Finder { script, function, unused, copies: BTreeMap::new(), count: 0, found };
            finder.statements(statements);
            found = finder.found;
        }
    }
    found.sort_by_key(|change| change.span.start);
    found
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
            Stmt::Remove(_, value) | Stmt::WaitUntil(value) => own_reads(value.into(), &mut live),
            Stmt::Call(call) => {
                live.extend(given(call));
                call.args.iter().for_each(|arg| own_reads(arg.into(), &mut live));
            }
            Stmt::Hook(hook) => {
                hook.slots.iter().for_each(|slot| own_reads(Piece::One(&slot.value), &mut live));
            }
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
    /// Where the changes start that nothing reads.
    unused: BTreeSet<usize>,
    /// By variable, the number of the copy and what it was made from.
    copies: BTreeMap<VarId, (usize, Original)>,
    count: usize,
    found: Vec<LostChange>,
}

impl Finder<'_> {
    fn statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            match statement {
                Stmt::Set(ids, Operand::Struct(value), None) => self.set(ids, self.original(ids[0], value)),
                Stmt::Store(stored) => self.store(stored),
                Stmt::Set(ids, _, Some(field)) => self.change(ids[0], *field),
                Stmt::Change(id, _, Some(field)) => self.change(*id, *field),
                Stmt::If(_, body, otherwise) => {
                    self.statements(body);
                    self.statements(otherwise);
                }
                Stmt::While(_, body) => self.statements(body),
                Stmt::For { start, step, body, .. } => {
                    self.statements(std::slice::from_ref(&**start));
                    self.statements(body);
                    self.statements(std::slice::from_ref(&**step));
                }
                _ => {}
            }
        }
    }

    /// What a variable with this first part is a copy of, if it gets this value.
    fn original(&self, first: VarId, value: &StructValue) -> Option<Original> {
        let first = &self.script.variables[first.0];
        // Without the name of the variable, as in `.pos.x`.
        let path = &first.name[root(&first.name).len()..];
        let place = |id: &VarId| self.script.variables[id.0].name.strip_suffix(path);
        match value {
            StructValue::Variables(from) => place(&from[0]).map(|name| Original::Place(name.into())),
            StructValue::Item(lists, _) => place(&lists[0]).map(|name| {
                let list = root(name);
                Original::Place(format!("{list}[...]{}", &name[list.len()..]))
            }),
            StructValue::Params(range) => self
                .function
                .and_then(|function| function.params[range.start].0.strip_suffix(path))
                .map(|name| Original::Param(name.into())),
            StructValue::New(..) | StructValue::Call(_) | StructValue::Part(..) => None,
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
        self.set(&ids, original.map(|all| all[0].clone()));
    }

    /// Remembers what a variable is a copy of, if it is one.
    fn set(&mut self, ids: &[VarId], original: Option<Original>) {
        // Other scripts and functions could read the others.
        if !matches!(self.script.variables[ids[0].0].scope, Scope::Event(_) | Scope::Function(_)) {
            return;
        }
        self.count += 1;
        for id in ids {
            match &original {
                Some(original) => self.copies.insert(*id, (self.count, original.clone())),
                None => self.copies.remove(id),
            };
        }
    }

    fn change(&mut self, id: VarId, field: Span) {
        if !self.unused.contains(&field.start) {
            return;
        }
        let Some((number, original)) = self.copies.get(&id).cloned() else { return };
        // Once for each copy is enough.
        self.copies.retain(|_, (other, _)| *other != number);
        let copy = root(&self.script.variables[id.0].name).to_owned();
        self.found.push(LostChange { copy, original, span: field });
    }
}

/// The variable or list that a value such as `player.pos.x` belongs to.
fn root(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

//! Finds functions that would be faster with `[no_refresh]`, and calls that do nothing.
//!
//! While something moves, Scratch only runs one round of every loop for each update of the screen. A calculation of 300
//! rounds then takes ten seconds instead of an instant. If nothing moves, or if what moves sleeps in between, there is
//! nothing to gain, and a function that waits for something would freeze the project. So this only looks for functions
//! that certainly just calculate.

use std::collections::BTreeSet;

use crate::blocks;
use crate::diagnostics::Span;
use crate::sema::{
    Call, Event, Expr, Function, FunctionBody, Hook, Piece, Scope, Script, Source, Stmt, Stored, StructValue,
    VarId,
};

/// What matters about the `on` blocks of a script. They are known by their position.
#[derive(Debug, Default)]
pub struct Timing {
    /// The functions that only calculate, but need an update of the screen for each round if something else moves.
    pub calculations: Vec<Calculation>,
    /// The `on` blocks that keep moving or changing something that is visible.
    pub animations: BTreeSet<usize>,
    /// Whether an `on` block can run several times at once, in different clones.
    pub has_clones: bool,
}

#[derive(Debug)]
pub struct Calculation {
    pub name: String,
    pub span: Span,
    /// Whether it is a function of the stage, though this is for the script of a sprite.
    pub from_stage: bool,
    /// The `on` blocks that use it.
    pub events: BTreeSet<usize>,
}

/// The calls that only work out a struct or list, which the script then does not use, where they are, and whether there
/// are lists in it. These are copied, so `moved(p);` does not change `p`, which is easy to forget.
pub fn discarded(script: &Script) -> Vec<(String, Span, bool)> {
    let finder = Finder::new(script);
    let is_own = |id: &VarId| {
        matches!(script.variables[id.0].scope, Scope::Function(_) | Scope::Returned | Scope::Passed)
    };
    let is_useless = |function: usize| {
        let facts = &finder.functions[function];
        script.functions[function].returns_copy() && !facts.has_effects && facts.changes.iter().all(is_own)
    };
    let bodies = script.functions.iter().filter_map(|function| match &function.body {
        // The ones of the stage are looked at with its own script.
        FunctionBody::Block { statements, .. } if !function.from_stage => Some(statements),
        _ => None,
    });
    let mut found = Vec::new();
    let mut waiting: Vec<&Stmt> =
        bodies.chain(script.events.iter().map(|event| &event.body)).flatten().collect();
    while let Some(statement) = waiting.pop() {
        match statement {
            Stmt::Call(call)
                if script.statement_calls.contains(&call.span.start) && is_useless(call.function.0) =>
            {
                let function = &script.functions[call.function.0];
                found.push((function.name.clone(), call.span, function.results == 0));
            }
            Stmt::If(_, body, otherwise) => waiting.extend(body.iter().chain(otherwise)),
            Stmt::While(_, body) | Stmt::Repeat(_, body) => waiting.extend(body),
            Stmt::For { start, step, body, .. } => {
                waiting.extend([&**start, &**step]);
                waiting.extend(body);
            }
            _ => {}
        }
    }
    found.sort_by_key(|(_, span, _)| span.start);
    found
}

pub fn timing(script: &Script, is_stage: bool) -> Timing {
    let finder = Finder::new(script);
    let events: Vec<Facts> = script
        .events
        .iter()
        .map(|event| {
            let mut facts = Facts::default();
            finder.statements(&event.body, &mut facts);
            facts
        })
        .collect();
    // Another script could show how far the function is, which only works if it can run in between. Seeing a list that is
    // half done is hardly ever useful, unless it is on the stage.
    let is_watched = |id: &VarId, event: usize| {
        if events.iter().any(|facts| facts.shown.contains(id)) {
            return true;
        }
        let variable = &script.variables[id.0];
        let mut others = events.iter().enumerate().filter(|(other, _)| *other != event);
        !variable.is_list
            && match variable.scope {
                Scope::Stage => true,
                Scope::TopLevel => is_stage || others.any(|(_, facts)| facts.reads.contains(id)),
                Scope::Event(_)
                | Scope::Function(_)
                | Scope::Placeholder(_)
                | Scope::Returned
                | Scope::Passed
                | Scope::Advance => false,
            }
    };
    let mut timing = Timing::default();
    let mut users = vec![BTreeSet::new(); script.functions.len()];
    let mut watched = BTreeSet::new();
    for (index, event) in script.events.iter().enumerate() {
        timing.has_clones |= event.event == Event::Cloned;
        if events[index].animates {
            timing.animations.insert(index);
        }
        let mut waiting: Vec<usize> = event.calls.iter().copied().collect();
        let mut seen = BTreeSet::new();
        while let Some(id) = waiting.pop() {
            let facts = &finder.functions[id];
            // What a function calls also runs at once if the function does.
            if !facts.repeats || !seen.insert(id) {
                continue;
            }
            let shows_progress = facts.progress.iter().any(|id| is_watched(id, index));
            if shows_progress {
                watched.insert(id);
            }
            if facts.does_more || shows_progress {
                waiting.extend(&script.functions[id].calls);
            } else {
                users[id].insert(index);
            }
        }
    }
    for (function, events) in script.functions.iter().zip(users) {
        // One script that needs to see the progress is enough, even if others use the function too, or a version of it
        // for other variables.
        let is_same = |other: &usize| {
            let other = &script.functions[*other];
            (other.span, other.from_stage) == (function.span, function.from_stage)
        };
        if !events.is_empty() && !watched.iter().any(is_same) {
            timing.calculations.push(Calculation {
                name: function.name.clone(),
                span: function.span,
                from_stage: function.from_stage,
                events,
            });
        }
    }
    timing
}

/// What some code does, including the functions that it calls.
#[derive(Debug, Default)]
struct Facts {
    /// Makes Scratch update the screen.
    moves: bool,
    glides: bool,
    /// Waits for some time, or for something to happen.
    waits: bool,
    /// Does something besides changing variables and returning a value.
    has_effects: bool,
    /// Does anything else than changing variables, or could take forever.
    does_more: bool,
    /// Lets the screen update in between, because of a loop or because it calls itself.
    repeats: bool,
    /// Moves in most updates of the screen, for a while.
    animates: bool,
    reads: BTreeSet<VarId>,
    changes: BTreeSet<VarId>,
    /// What it changes between updates of the screen.
    progress: BTreeSet<VarId>,
    /// What it shows on the stage.
    shown: BTreeSet<VarId>,
}

impl Facts {
    fn add(&mut self, other: &Facts) {
        self.moves |= other.moves;
        self.glides |= other.glides;
        self.waits |= other.waits;
        self.has_effects |= other.has_effects;
        self.does_more |= other.does_more;
        self.repeats |= other.repeats;
        self.animates |= other.animates;
        self.reads.extend(&other.reads);
        self.changes.extend(&other.changes);
        self.progress.extend(&other.progress);
        self.shown.extend(&other.shown);
    }

    /// The screen does not update in between.
    fn run_at_once(&mut self) {
        self.repeats = false;
        self.progress.clear();
        self.animates = false;
    }
}

struct Finder {
    functions: Vec<Facts>,
}

impl Finder {
    fn new(script: &Script) -> Self {
        let mut finder = Finder { functions: Vec::new() };
        for (index, function) in script.functions.iter().enumerate() {
            // Functions can only use those that come before them, and the ones that call them back.
            let facts = finder.function(function);
            finder.functions.push(facts);
            if function.cycle.len() > 1 && function.cycle.last() == Some(&index) {
                // Whatever one of them does, all of them can lead to.
                let mut all = Facts::default();
                function.cycle.iter().for_each(|id| all.add(&finder.functions[*id]));
                for id in &function.cycle {
                    finder.functions[*id].add(&all);
                    script.functions[*id].runs_at_once().then(|| finder.functions[*id].run_at_once());
                }
            }
        }
        finder
    }

    fn function(&self, function: &Function) -> Facts {
        let mut facts = Facts::default();
        match &function.body {
            FunctionBody::Binding(hook) => self.hook(hook, &mut facts),
            FunctionBody::Block { statements } => {
                self.statements(statements, &mut facts);
                if function.calls_itself() {
                    facts.repeats = true;
                    facts.progress = facts.changes.clone();
                    facts.animates |= facts.moves && !facts.waits;
                    // Without arguments, it most likely waits for something.
                    facts.does_more |= function.params.is_empty();
                }
            }
        }
        // Calculations of the library already run at once.
        if function.runs_at_once() {
            facts.run_at_once();
        }
        facts
    }

    fn statements(&self, statements: &[Stmt], facts: &mut Facts) {
        for statement in statements {
            self.statement(statement, facts);
        }
    }

    fn statement(&self, statement: &Stmt, facts: &mut Facts) {
        match statement {
            Stmt::Set(ids, value, _) | Stmt::Add(ids, value) => {
                facts.changes.extend(ids);
                self.value(value, facts);
            }
            Stmt::Store(stored) => {
                for Stored { ids, value } in stored {
                    facts.changes.extend(ids);
                    match value {
                        Source::Value(value) => self.value(value, facts),
                        Source::Items(items) => items.iter().for_each(|item| self.value(item, facts)),
                        Source::List(lists) => facts.reads.extend(lists),
                    }
                }
            }
            Stmt::Change(id, value, _) => {
                facts.changes.insert(*id);
                self.value(value, facts);
            }
            Stmt::Remove(ids, index) => {
                facts.changes.extend(ids);
                self.value(index, facts);
            }
            Stmt::Fill(ids, items) => {
                facts.changes.extend(ids);
                items.iter().for_each(|item| self.value(item, facts));
            }
            Stmt::Insert(ids, index, value) | Stmt::Replace(ids, index, value) => {
                facts.changes.extend(ids);
                self.value(index, facts);
                self.value(value, facts);
            }
            Stmt::Update(id, index, _, value) => {
                facts.changes.insert(*id);
                self.value(index, facts);
                self.value(value, facts);
            }
            Stmt::Show(ids, is_shown) => {
                facts.has_effects = true;
                facts.does_more = true;
                if *is_shown {
                    facts.shown.extend(ids);
                }
            }
            Stmt::Print(value) => {
                facts.has_effects = true;
                facts.does_more = true;
                self.value(value, facts);
            }
            // What it reads does not matter, because nothing goes on after it.
            Stmt::Fail(..) | Stmt::At(_) => {}
            Stmt::Send { values, call, .. } => {
                values.iter().for_each(|value| self.value(value, facts));
                self.call(call, facts);
            }
            Stmt::Call(call) => self.call(call, facts),
            Stmt::Hook(hook) => self.hook(hook, facts),
            Stmt::Break | Stmt::Continue | Stmt::Return(None) => {}
            Stmt::Return(Some(value)) => self.value(value, facts),
            Stmt::If(condition, body, otherwise) => {
                self.value(condition, facts);
                self.statements(body, facts);
                self.statements(otherwise, facts);
            }
            Stmt::While(condition, body) => self.repeat(condition, body, None, facts),
            Stmt::Repeat(count, body) => {
                self.value(count, facts);
                self.rounds(body, facts);
            }
            Stmt::WaitUntil(condition) => {
                self.value(condition, facts);
                facts.waits = true;
                facts.has_effects = true;
                facts.does_more = true;
            }
            Stmt::For { start, condition, step, body, .. } => {
                self.statement(start, facts);
                self.repeat(condition, body, Some(step), facts);
            }
        }
    }

    fn repeat(&self, condition: &Expr, body: &[Stmt], step: Option<&Stmt>, facts: &mut Facts) {
        let mut round = Facts::default();
        self.value(condition, &mut round);
        self.statements(body, &mut round);
        if let Some(step) = step {
            self.statement(step, &mut round);
        }
        round.repeats = true;
        round.progress = round.changes.clone();
        round.animates |= round.glides || round.moves && !round.waits;
        // Something has to bring the end closer. Otherwise, the loop waits for another script or never ends. One that
        // does nothing is there to take time.
        let mut read = BTreeSet::new();
        own_reads(condition.into(), &mut read);
        round.does_more |= body.is_empty() || read.is_disjoint(&round.changes);
        facts.add(&round);
    }

    /// A loop that runs these a number of times.
    fn rounds(&self, body: &[Stmt], facts: &mut Facts) {
        let mut round = Facts::default();
        self.statements(body, &mut round);
        round.repeats = true;
        round.progress = round.changes.clone();
        round.animates |= round.glides || round.moves && !round.waits;
        round.does_more |= body.is_empty();
        facts.add(&round);
    }

    fn call(&self, call: &Call, facts: &mut Facts) {
        call.args.iter().for_each(|arg| self.value(arg, facts));
        self.statements(&call.before, facts);
        // Missing for the function itself, which adds nothing new.
        if let Some(called) = self.functions.get(call.function.0) {
            facts.add(called);
        }
    }

    fn hook(&self, hook: &Hook, facts: &mut Facts) {
        facts.moves |= blocks::redraws(&hook.opcode);
        facts.glides |= hook.opcode.starts_with("motion_glide");
        facts.waits |= blocks::pauses(&hook.opcode);
        facts.has_effects |= !blocks::find(&hook.opcode).is_some_and(|block| block.returns_value);
        // Everything else has an effect, or depends on something that could change.
        facts.does_more |= !hook.opcode.starts_with("operator_");
        hook.slots.iter().for_each(|slot| self.value(&slot.value, facts));
    }

    fn value<'a>(&self, value: impl Into<Piece<'a>>, facts: &mut Facts) {
        match value.into() {
            Piece::One(Expr::Call(call)) | Piece::Struct(StructValue::Call(call)) | Piece::Call(call) => {
                self.call(call, facts)
            }
            Piece::One(Expr::After(statements, value)) => {
                self.statements(statements, facts);
                self.value(&**value, facts);
            }
            Piece::Struct(StructValue::After(statements, value)) => {
                self.statements(statements, facts);
                self.value(Piece::Struct(value), facts);
            }
            Piece::One(Expr::Hook(hook)) => self.hook(hook, facts),
            other => {
                facts.reads.extend(variables(other));
                other.inside().into_iter().for_each(|part| self.value(part, facts));
            }
        }
    }
}

/// The variables or lists that the outermost part of a value reads.
fn variables(value: Piece) -> Vec<VarId> {
    match value {
        Piece::One(
            Expr::Variable(id)
            | Expr::Length(id)
            | Expr::Item(id, _)
            | Expr::Cell(id, ..)
            | Expr::RowLength(id, _),
        ) => vec![*id],
        Piece::One(Expr::Contains(ids, ..) | Expr::IndexOf(ids, ..)) => ids.clone(),
        Piece::Struct(StructValue::Variables(ids) | StructValue::Item(ids, _)) => ids.clone(),
        Piece::One(Expr::Call(call)) | Piece::Struct(StructValue::Call(call)) | Piece::Call(call) => {
            given(call)
        }
        Piece::Lists(ids) => ids.to_vec(),
        _ => Vec::new(),
    }
}

/// The variables and lists that a function gets to use directly.
pub fn given(call: &Call) -> Vec<VarId> {
    let own = call.passed.iter().map(|(own, _)| *own);
    call.places.iter().flat_map(|place| &place.parts).copied().chain(own).collect()
}

/// Adds what a value reads without the functions that it calls.
pub fn own_reads(value: Piece, read: &mut BTreeSet<VarId>) {
    read.extend(variables(value));
    value.inside().into_iter().for_each(|part| own_reads(part, read));
}

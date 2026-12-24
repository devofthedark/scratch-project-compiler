//! Finds functions that would be faster with `[no_refresh]`.
//!
//! While something moves, Scratch only runs one round of every loop for each update of the screen. A calculation of 300
//! rounds then takes ten seconds instead of an instant. If nothing moves, or if what moves sleeps in between, there is
//! nothing to gain, and a function that waits for something would freeze the project. So this only looks for functions
//! that certainly just calculate.

use std::collections::BTreeSet;

use crate::blocks;
use crate::diagnostics::Span;
use crate::sema::{Event, Expr, Function, FunctionBody, Hook, Scope, Script, Stmt, VarId};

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
    /// The `on` blocks that use it.
    pub events: BTreeSet<usize>,
}

pub fn timing(script: &Script, is_stage: bool) -> Timing {
    let mut finder = Finder { functions: Vec::new() };
    for function in &script.functions {
        // Functions can only use themselves and those that come before them.
        let facts = finder.function(function);
        finder.functions.push(facts);
    }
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
    // half done is hardly ever useful.
    let is_watched = |id: &VarId, event: usize| {
        let variable = &script.variables[id.0];
        let mut others = events.iter().enumerate().filter(|(other, _)| *other != event);
        !variable.is_list
            && match variable.scope {
                Scope::Stage => true,
                Scope::TopLevel => is_stage || others.any(|(_, facts)| facts.reads.contains(id)),
                Scope::Event(_) | Scope::Function(_) => false,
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
    for (id, (function, events)) in script.functions.iter().zip(users).enumerate() {
        // One script that needs to see the progress is enough, even if others use the function too.
        if !events.is_empty() && !watched.contains(&id) {
            timing.calculations.push(Calculation {
                name: function.name.clone(),
                span: function.span,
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
}

impl Facts {
    fn add(&mut self, other: &Facts) {
        self.moves |= other.moves;
        self.glides |= other.glides;
        self.waits |= other.waits;
        self.does_more |= other.does_more;
        self.repeats |= other.repeats;
        self.animates |= other.animates;
        self.reads.extend(&other.reads);
        self.changes.extend(&other.changes);
        self.progress.extend(&other.progress);
    }
}

struct Finder {
    functions: Vec<Facts>,
}

impl Finder {
    fn function(&self, function: &Function) -> Facts {
        let mut facts = Facts::default();
        match &function.body {
            FunctionBody::Binding(hook) => self.hook(hook, &mut facts),
            FunctionBody::Block { statements, calls_itself } => {
                self.statements(statements, &mut facts);
                if *calls_itself {
                    facts.repeats = true;
                    facts.progress = facts.changes.clone();
                    facts.animates |= facts.moves && !facts.waits;
                    // Without arguments, it most likely waits for something.
                    facts.does_more |= function.params.is_empty();
                }
            }
        }
        // Calculations of the library already run at once.
        if function.no_refresh || function.in_library {
            facts.repeats = false;
            facts.progress.clear();
            facts.animates = false;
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
            Stmt::Set(id, value)
            | Stmt::Change(id, value)
            | Stmt::Add(id, value)
            | Stmt::Remove(id, value) => {
                facts.changes.insert(*id);
                self.expr(value, facts);
            }
            Stmt::Fill(id, items) => {
                facts.changes.insert(*id);
                items.iter().for_each(|item| self.expr(item, facts));
            }
            Stmt::Insert(id, index, value)
            | Stmt::Replace(id, index, value)
            | Stmt::Update(id, index, _, value) => {
                facts.changes.insert(*id);
                self.expr(index, facts);
                self.expr(value, facts);
            }
            Stmt::Call(call) => self.call(call.function.0, &call.args, facts),
            Stmt::Hook(hook) => self.hook(hook, facts),
            Stmt::Break | Stmt::Continue | Stmt::Return(None) => {}
            Stmt::Return(Some(value)) => self.expr(value, facts),
            Stmt::If(condition, body, otherwise) => {
                self.expr(condition, facts);
                self.statements(body, facts);
                self.statements(otherwise, facts);
            }
            Stmt::While(condition, body) => self.repeat(condition, body, None, facts),
            Stmt::WaitUntil(condition) => {
                self.expr(condition, facts);
                facts.waits = true;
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
        self.expr(condition, &mut round);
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
        own_reads(condition, &mut read);
        round.does_more |= body.is_empty() || read.is_disjoint(&round.changes);
        facts.add(&round);
    }

    fn call(&self, function: usize, args: &[Expr], facts: &mut Facts) {
        args.iter().for_each(|arg| self.expr(arg, facts));
        // Missing for the function itself, which adds nothing new.
        if let Some(called) = self.functions.get(function) {
            facts.add(called);
        }
    }

    fn hook(&self, hook: &Hook, facts: &mut Facts) {
        facts.moves |= blocks::redraws(&hook.opcode);
        facts.glides |= hook.opcode.starts_with("motion_glide");
        facts.waits |= blocks::pauses(&hook.opcode);
        // Everything else has an effect, or depends on something that could change.
        facts.does_more |= !hook.opcode.starts_with("operator_");
        hook.slots.iter().for_each(|slot| self.expr(&slot.value, facts));
    }

    fn expr(&self, expr: &Expr, facts: &mut Facts) {
        match expr {
            Expr::Call(call) => self.call(call.function.0, &call.args, facts),
            Expr::Hook(hook) => self.hook(hook, facts),
            _ => {
                facts.reads.extend(variable(expr));
                parts(expr).into_iter().for_each(|part| self.expr(part, facts));
            }
        }
    }
}

/// The values that an expression is made of.
fn parts(expr: &Expr) -> Vec<&Expr> {
    match expr {
        Expr::Number(_)
        | Expr::Text(_)
        | Expr::Bool(_)
        | Expr::Variable(_)
        | Expr::Param(_)
        | Expr::Length(_) => Vec::new(),
        Expr::Call(call) => call.args.iter().collect(),
        Expr::Hook(hook) => hook.slots.iter().map(|slot| &slot.value).collect(),
        Expr::Negate(value)
        | Expr::Not(value)
        | Expr::Item(_, value)
        | Expr::Contains(_, value, _)
        | Expr::IndexOf(_, value, _)
        | Expr::IsNum(value) => vec![value],
        Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::Mismatch(left, right) => {
            vec![left, right]
        }
    }
}

/// The variable or list that the outermost part of an expression reads.
fn variable(expr: &Expr) -> Option<VarId> {
    match expr {
        Expr::Variable(id)
        | Expr::Length(id)
        | Expr::Item(id, _)
        | Expr::Contains(id, ..)
        | Expr::IndexOf(id, ..) => Some(*id),
        _ => None,
    }
}

/// Adds what an expression reads without the functions that it calls.
fn own_reads(expr: &Expr, read: &mut BTreeSet<VarId>) {
    read.extend(variable(expr));
    parts(expr).into_iter().for_each(|part| own_reads(part, read));
}

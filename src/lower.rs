//! Rewrites a checked script into things Scratch has blocks for.
//!
//! Scratch custom blocks cannot be used as values, so every call to one is moved in front of the statement that
//! needs it, and its result is kept in a temporary variable, unless the next block can read it right away. A
//! consequence is that calls run before the rest of their statement, left to right. Everything else is read after them.
//! That includes what `==`, `contains` and `index_of` read, though these can take a custom block too.
//!
//! Functions that only return a small calculation do not need a call. The calculation goes where the call was, if no
//! other call in the statement could change what it reads.
//!
//! Another exception is a call on the right of `&&` or `||`. The left side is worked out first, and the call goes inside
//! an `if` block, so that it only runs if the left side does not decide the result.
//!
//! Scratch cannot leave a loop early either. What comes after a `break` or `continue` goes inside an `if` block that
//! does not run after it, and a variable tells the loop to stop.

mod debugging;

use std::collections::{BTreeMap, BTreeSet};

use self::debugging::Check;
pub use self::debugging::{Debugging, output, output_display};
use crate::blocks;
use crate::diagnostics::{Diagnostic, Result, Span};
use crate::fold::{self, literal_bool, not, operator};
use crate::hints::{self, Timing};
use crate::instances;
use crate::lengths::{self, Items};
use crate::letters::{self, is_caseless};
use crate::lost::{self, LostChange};
use crate::optimize;
use crate::sema::{
    self, Call, Case, Display, Event, Expr, FunctionBody, FunctionId, Hook, Initial, MessageUse, NameKind,
    NameUse, Operand, Piece, Scope, Script, Search, Shared, SlotKind, Source, Stmt, Stored, StructValue,
    Type, VarId, Warning,
};
use crate::syntax::ast::{BinaryOp, Kept, number_text};
use crate::syntax::parser::MAX_EXPR_DEPTH;

/// Bindings are copied into each other, so a short script could ask for an enormous number of blocks.
const MAX_BINDING_BLOCKS: usize = 10_000;
const MAX_BINDING_NESTING: usize = 500;

/// Goes in front of two texts to compare them, because Scratch never takes text that starts with it for a number.
const TEXT_LETTER: &str = "x";

/// What the names of variables on Scratch's servers have to start with. Names in scripts cannot have a cloud in them.
const CLOUD: &str = "\u{2601} ";

/// How many blocks a function can have to be copied to where it is called. As in `size`, plain values count too.
const MAX_INLINE_BLOCKS: usize = 20;

/// How many blocks the position of an item can have to be worked out twice, instead of keeping it in a variable.
const MAX_COPIED_BLOCKS: usize = 12;

/// A Scratch variable or list.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VarRef {
    pub name: String,
    pub id: String,
    /// Decides what it holds before it is set. Variables made by the compiler can hold anything, and count as `Num`.
    pub ty: Type,
    pub is_list: bool,
}

impl VarRef {
    /// Whether it is on Scratch's servers.
    pub fn is_cloud(&self) -> bool {
        self.name.starts_with(CLOUD)
    }
}

#[derive(Debug)]
pub struct Program {
    pub is_stage: bool,
    /// Variables to create in this target.
    pub variables: Vec<VarRef>,
    /// The names of the variables outside every function and `on` block that are not called like in the script, by how the
    /// script writes them.
    pub renamed: BTreeMap<String, String>,
    /// The variables and lists that the scripts show on the stage at some point. Some can be the stage's.
    pub shown: BTreeSet<VarRef>,
    /// What the top-level variables start from, by identifier.
    pub initial: BTreeMap<String, Literal>,
    /// The lists of the script, and the ones that hold the variables of functions that are waiting for a call to
    /// themselves to finish.
    pub lists: Vec<VarRef>,
    pub procedures: Vec<Procedure>,
    pub scripts: Vec<EventScript>,
    /// Gives the top-level variables their first value again. Has to run before every `on` block.
    pub reset: Vec<Block>,
    /// The messages that the script sends and receives, and where.
    pub sent: Vec<MessageUse>,
    pub received: Vec<MessageUse>,
    /// The variables for the values of messages that the scripts use, which the stage then has to have.
    pub message_values: BTreeSet<VarRef>,
    /// The written-out names of other things in the project.
    pub names: Vec<NameUse>,
    /// The types of the values that clones of the sprite get.
    pub clone_values: Vec<String>,
    /// The functions of the stage that this sprite uses, by where their name is in the stage's script.
    pub from_stage: Vec<Span>,
    /// The functions of the script that are left out because nothing needs them, and where they are.
    pub unused: Vec<(String, Span)>,
    /// The structs that the script declares, but does not use, and where.
    pub unused_structs: Vec<(String, Span)>,
    /// What else is most likely a mistake.
    pub warnings: Vec<Warning>,
    pub displays: Vec<ShownAs>,
    pub items: Items,
    /// The structs of the stage that a sprite uses.
    pub structs_from_stage: BTreeSet<String>,
    /// The calls that only work out a struct or list that nothing uses, by function, where they are, and whether there are
    /// lists in it.
    pub discarded: Vec<(String, Span, bool)>,
    /// The changes to copies of structs that nothing uses.
    pub lost: Vec<LostChange>,
    /// The names of the stage's variables and lists that the script changes.
    pub changes_of_shared: BTreeSet<String>,
    pub timing: Timing,
    /// The lists of `letters` that the scripts use, which the stage then has to have.
    pub letter_lists: BTreeSet<VarRef>,
    /// Whether the scripts need the list of `debugging::output`, which the stage then has to have.
    pub has_output: bool,
}

/// A value that is written out in the script.
#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    Text(String),
    Bool(bool),
    List(Vec<Literal>),
}

impl Literal {
    /// `value` has been checked to be written out.
    fn new(value: &Expr) -> Self {
        match value {
            Expr::Number(value) => Literal::Number(*value),
            Expr::Text(text) => Literal::Text(text.clone()),
            Expr::Bool(value) => Literal::Bool(*value),
            other => unreachable!("not written out: {other:?}"),
        }
    }
}

#[derive(Debug)]
pub struct EventScript {
    pub event: Event,
    pub body: Vec<Block>,
}

#[derive(Debug)]
pub struct Procedure {
    /// How Scratch identifies a custom block: its label with a `%s` for each argument.
    pub proccode: String,
    pub params: Vec<String>,
    pub body: Vec<Block>,
    /// Whether Scratch runs it all at once, instead of updating the screen after every round of a loop.
    pub warp: bool,
}

#[derive(Debug, Clone)]
pub enum Block {
    Set(VarRef, Value),
    /// Adds to a variable.
    Change(VarRef, Value),
    Call {
        proccode: String,
        args: Vec<Value>,
        uses: Uses,
    },
    Hook(HookBlock),
    /// The second list runs if the condition is false.
    If(Value, Vec<Block>, Vec<Block>),
    RepeatUntil(Value, Vec<Block>),
    /// Runs the blocks this many times, which is only worked out once.
    Repeat(Value, Vec<Block>),
    Stop,
    /// Only exists until the loop around it is complete. See `Lowerer::repeat`.
    Jump(Jump),
    /// Adds a value to the end of the list.
    Append(VarRef, Value),
    /// List, position, value. Positions are the ones Scratch uses, which start at 1.
    Insert(VarRef, Value, Value),
    Replace(VarRef, Value, Value),
    Remove(VarRef, Value),
    /// Copies the end of the list into the second variable, leaving it in place.
    Restore(VarRef, VarRef),
    RemoveLast(VarRef),
    Clear(VarRef),
    /// Shows a variable or list on the stage, or hides it if this is `false`.
    Show(VarRef, bool),
}

/// The variables and lists that a custom block uses besides its own.
#[derive(Debug, Clone, Default)]
pub struct Uses {
    /// The ones that it can read, and maybe change.
    pub given: Vec<VarRef>,
    /// The lists that it fills anew.
    pub filled: Vec<VarRef>,
    /// What to copy right before the call, and back after it.
    pub passed: Vec<Passed>,
}

/// A variable or list that a function which calls itself passes on.
#[derive(Debug, Clone)]
pub struct Passed {
    own: VarRef,
    /// What the called function uses in its place.
    other: VarRef,
    before: Block,
    after: Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jump {
    Break,
    Continue,
}

#[derive(Debug, Clone)]
pub enum Value {
    /// A number that is written out in the script. Scratch keeps those as text.
    Number(f64),
    /// The result of a calculation. Unlike text, `say` rounds it, and it is never the name of a costume.
    Computed(f64),
    Text(String),
    Variable(VarRef),
    Param(String),
    Operator(Operator, Box<Value>, Box<Value>),
    Not(Box<Value>),
    Hook(HookBlock),
    /// The item of a list at a position, which starts at 1.
    Item(VarRef, Box<Value>),
    Length(VarRef),
    Contains(VarRef, Box<Value>),
    /// The position of the first item that Scratch thinks is equal, or 0.
    Position(VarRef, Box<Value>),
}

#[derive(Debug, Clone)]
pub struct HookBlock {
    pub opcode: String,
    pub inputs: Vec<(String, HookInput)>,
}

#[derive(Debug, Clone)]
pub enum HookInput {
    Value(Type, Value),
    Color(Value),
    Field(Value),
    Menu {
        opcode: String,
        /// The option that the menu shows under a value that is worked out.
        shown: String,
        value: Value,
        /// Whether the value is a `num`.
        is_number: bool,
    },
    /// The name of a message, as a text.
    Message(Value),
}

impl HookInput {
    fn value(&self) -> &Value {
        match self {
            HookInput::Value(_, value)
            | HookInput::Color(value)
            | HookInput::Field(value)
            | HookInput::Message(value)
            | HookInput::Menu { value, .. } => value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    And,
    Or,
    Equal,
    Greater,
    Less,
    Join,
}

/// How the display of a variable or list looks, and where a script says so.
#[derive(Debug)]
pub struct ShownAs {
    pub variable: VarRef,
    pub display: Display,
    pub span: Span,
    pub from_stage: bool,
}

/// What a sprite needs to know about the stage.
#[derive(Debug, Default)]
pub struct Stage {
    /// Structs and variables that sprite scripts can use.
    pub shared: Shared,
    /// Every variable the stage has in Scratch. The editor refuses a sprite variable with the same name.
    pub taken: BTreeSet<String>,
}

/// `target` is the sprite's name, or `.` for the stage.
pub fn lower(source: &Script, target: &str, stage: &Stage, debugging: &Debugging) -> Result<Program> {
    let filled = instances::fill_in(source)?;
    let script = filled.as_ref().unwrap_or(source);
    let copies = Copies::new(script);
    let mut names =
        Names { target, taken: stage.taken.clone(), created: Vec::new(), compiler: BTreeMap::new() };
    let variables = create_variables(script, &copies, &mut names);
    let mut lowerer = Lowerer {
        script,
        proccodes: proccodes(script, &copies),
        copies,
        variables,
        results: vec![names.compiler("return value", Owner::Target, "", false)],
        names,
        searches: BTreeMap::new(),
        copiers: BTreeMap::new(),
        comparisons: BTreeMap::new(),
        debugging,
        checks: BTreeMap::new(),
        place: None,
        event: 0,
        function: None,
        next_temporary: 0,
        loops: 0,
        temporaries: BTreeSet::new(),
        delayed: Vec::new(),
        binding_nesting: 0,
        calls: Vec::new(),
        sizes: Vec::new(),
        inlines: false,
        too_large: None,
    };
    for function in &script.functions {
        // Bindings can only use functions that come before them.
        let calls = match &function.body {
            FunctionBody::Block { .. } if function.is_text_search() => Calls::Pure,
            FunctionBody::Block { .. } => Calls::Functions,
            FunctionBody::Binding(hook) => lowerer.calls_in(slot_values(hook)),
        };
        lowerer.calls.push(calls);
        let size = lowerer.function_size(function);
        lowerer.sizes.push(size);
    }
    let mut procedures = Vec::new();
    // The scripts that need a list for functions that call themselves.
    let mut stacks: BTreeMap<usize, VarRef> = BTreeMap::new();
    for (index, function) in script.functions.iter().enumerate() {
        let FunctionBody::Block { statements } = &function.body else { continue };
        if !function.used {
            continue;
        }
        for event in lowerer.copies.events[index].clone() {
            lowerer.event = event;
            lowerer.function = Some(FunctionId(index));
            lowerer.temporaries.clear();
            let mut body = lowerer.statements(statements, &Params::Own(function));
            // Before looking for what to save around calls, so that nothing is saved for a copy that is gone.
            optimize::read_results_directly(&mut body, &lowerer.results, &lowerer.temporaries);
            optimize::drop_last_stop(&mut body);
            let proccode = lowerer.proccodes[&(index, event)].clone();
            if function.calls_itself() || function.circle.is_some() {
                let mut owned = lowerer.owned_variables(FunctionId(index));
                let parts = function.places.iter().flat_map(|place| &place.parts);
                let passed = parts.filter(|part| script.variables[part.0].scope == Scope::Passed);
                let passed: BTreeSet<VarRef> = passed.map(|part| lowerer.variable(*part)).collect();
                owned.extend(passed.iter().cloned());
                let stack = lowerer.names.compiler(
                    "saved values",
                    Owner::Event(event),
                    lowerer.copies.owner(event),
                    true,
                );
                // Any of these can end up here again, or in another version that is passed the same.
                let versions =
                    script.functions.iter().enumerate().filter(|(_, other)| {
                        !passed.is_empty() && other.used && other.circle == function.circle
                    });
                let circle = versions.map(|(id, _)| id).chain(function.cycle.iter().copied());
                let copies = circle.map(|id| (id, lowerer.copies.copy(id, event)));
                let proccodes = copies.map(|copy| lowerer.proccodes[&copy].as_str()).collect();
                let recursion = Recursion { proccodes, owned, passed, stack: &stack };
                let mut saved = Vec::new();
                recursion.protect(&mut body, BTreeSet::new(), &mut saved);
                let lists: BTreeSet<&VarRef> = saved.iter().filter(|variable| variable.is_list).collect();
                procedures.extend(lists.into_iter().flat_map(|list| savers(list, &stack)));
                if !saved.is_empty() {
                    stacks.insert(event, stack);
                }
            }
            procedures.push(Procedure {
                proccode,
                params: function.params.iter().map(|(name, _)| name.clone()).collect(),
                // Library functions that only work something out have nothing to show in between.
                warp: function.no_refresh || function.in_library && !runs_scratch_blocks(&body),
                body: keep_going_after_caps(body),
            });
        }
    }
    lowerer.function = None;
    let mut scripts = Vec::new();
    for (index, event) in script.events.iter().enumerate() {
        lowerer.event = index;
        let mut body = lowerer.received(event);
        body.append(&mut lowerer.statements(&event.body, &Params::Filled(Vec::new())));
        optimize::read_results_directly(&mut body, &lowerer.results, &lowerer.temporaries);
        if let Some(stack) = stacks.get(&index) {
            // Stopping a script in the middle of a call leaves values behind.
            body.insert(0, Block::Clear(stack.clone()));
        }
        scripts.push(EventScript { event: event.event.clone(), body: keep_going_after_caps(body) });
    }
    if let Some((error, function)) = lowerer.too_large {
        // A function of the stage is in another file, so the error has to be at a call in this one.
        let reaches = |start: usize, end: usize| {
            let mut waiting = vec![start];
            let mut seen = BTreeSet::new();
            while let Some(index) = waiting.pop() {
                if seen.insert(index) {
                    waiting.extend(&script.functions[index].calls);
                }
            }
            seen.contains(&end)
        };
        let first_call = function.filter(|id| script.functions[id.0].from_stage).and_then(|id| {
            let functions = script.functions.iter().enumerate();
            functions.filter(|(index, _)| reaches(*index, id.0)).find_map(|(_, function)| function.first_call)
        });
        return Err(Diagnostic { span: first_call.unwrap_or(error.span), ..error });
    }
    procedures.extend(std::mem::take(&mut lowerer.searches).into_values());
    procedures.extend(std::mem::take(&mut lowerer.copiers).into_values());
    procedures.extend(std::mem::take(&mut lowerer.comparisons).into_values());
    procedures.extend(std::mem::take(&mut lowerer.checks).into_values());
    optimize::drop_uncalled(&mut procedures, &scripts);
    let mut initial = BTreeMap::new();
    let mut reset = Vec::new();
    let nothing = Params::Filled(Vec::new());
    for (id, value) in &script.initial {
        let variable = lowerer.variable(*id);
        let resets = reset.len();
        let literal = match value {
            Initial::Value(value) => {
                let set = Block::Set(variable.clone(), lowerer.expr(value, &nothing, &mut Vec::new()));
                reset.push(set);
                Literal::new(value)
            }
            Initial::List(items) => {
                reset.push(Block::Clear(variable.clone()));
                for item in items {
                    let item = lowerer.expr(item, &nothing, &mut Vec::new());
                    reset.push(Block::Append(variable.clone(), item));
                }
                Literal::List(items.iter().map(Literal::new).collect())
            }
        };
        if script.variables[id.0].kept.is_some() || script.variables[id.0].is_constant {
            reset.truncate(resets);
        }
        initial.insert(variable.id, literal);
    }
    let mut used = BTreeSet::new();
    procedures.iter().for_each(|procedure| collect_used(&procedure.body, &mut used));
    scripts.iter().for_each(|script| collect_used(&script.body, &mut used));
    let mut shown = BTreeSet::new();
    procedures.iter().for_each(|procedure| collect_shown(&procedure.body, &mut shown));
    scripts.iter().for_each(|script| collect_shown(&script.body, &mut shown));
    let displays = script.displays.iter().map(|display| ShownAs {
        variable: lowerer.variable(display.variable),
        display: display.display,
        span: display.span,
        from_stage: display.from_stage,
    });
    let displays = displays.collect();
    let mut renamed = BTreeMap::new();
    for (index, variable) in script.variables.iter().enumerate() {
        if variable.scope == Scope::TopLevel && !variable.is_constant && !variable.is_list {
            let name = lowerer.variable(VarId(index)).name;
            if name != variable.name {
                renamed.insert(variable.name.clone(), name);
            }
        }
    }
    let Names { mut created, compiler, .. } = lowerer.names;
    let compiler: BTreeSet<VarRef> = compiler.into_values().collect();
    used.extend(stacks.into_values());
    created.retain(|variable| !compiler.contains(variable) || used.contains(variable));
    let (lists, variables) = created.into_iter().partition(|variable| variable.is_list);
    // The library is meant to have more than a script needs, and `[stdcall]` functions are never blocks of their own.
    let unused = source.functions.iter().filter(|function| {
        !function.used && function.is_own() && matches!(function.body, FunctionBody::Block { .. })
    });
    // One for every type is a function for each type that something calls it with.
    let is_used =
        |span: Span| source.functions.iter().any(|other| other.used && other.is_own() && other.span == span);
    let unused =
        unused.map(|function| (function.name.clone(), function.span)).chain(source.uncalled.iter().cloned());
    let mut unused: Vec<(String, Span)> = unused.filter(|(_, span)| !is_used(*span)).collect();
    unused.sort_by_key(|(_, span)| span.start);
    unused.dedup();
    let from_stage = script.functions.iter().filter(|function| function.used && function.from_stage);
    let from_stage: Vec<Span> = from_stage.map(|function| function.span).collect();
    // The other names in a function of the stage mean the same everywhere.
    let depends_on_target = |name: &NameUse| {
        matches!(name.kind, NameKind::Costume | NameKind::Sound)
            && name.function.is_some_and(|function| from_stage.contains(&function))
    };
    // The stage has no versions of a function for every type that only sprites call.
    let versions = source.functions.iter().filter(|function| function.is_version && function.from_stage);
    let versions: Vec<Span> = versions.map(|function| function.span).collect();
    let is_in_version = |name: &NameUse| {
        name.function.is_some_and(|function| versions.contains(&function))
            && !matches!(name.kind, NameKind::Costume | NameKind::Sound)
    };
    let is_reported = |name: &&NameUse| !name.from_stage || depends_on_target(name) || is_in_version(name);
    let names = script.names.iter().filter(is_reported);
    Ok(Program {
        is_stage: target == ".",
        unused,
        unused_structs: source.unused_structs.clone(),
        warnings: source.warnings.clone(),
        displays,
        items: lengths::find(script, target == "."),
        structs_from_stage: source.structs_from_stage.clone(),
        discarded: hints::discarded(source),
        lost: lost::changes(source),
        changes_of_shared: lost::changes_of_shared(source, target == "."),
        timing: hints::timing(script, target == "."),
        letter_lists: letters::lists()
            .with_items()
            .map(|(list, _)| list)
            .into_iter()
            .filter(|l| used.contains(l))
            .collect(),
        has_output: shown.contains(&debugging::output()),
        message_values: used.iter().filter(|variable| is_message_value(variable)).cloned().collect(),
        variables,
        renamed,
        shown,
        initial,
        lists,
        procedures,
        scripts,
        reset,
        sent: script.sent.clone(),
        received: script.received.clone(),
        names: names.cloned().collect(),
        clone_values: script.clone_values.clone(),
        from_stage,
    })
}

/// Decides which functions need several custom blocks.
///
/// The variables of a function exist once in Scratch, and not once for each call. If another script can run in the
/// middle of a function and calls it too, the two would overwrite each other's variables. Every script that uses such
/// a function therefore gets its own copy. Scratch never runs the same script twice at once in one sprite or clone.
struct Copies {
    /// For each function, the scripts that have a copy, by position. The first copy is also for all other scripts.
    events: Vec<Vec<usize>>,
    /// What to call each script in the names of variables and custom blocks.
    labels: Vec<String>,
}

impl Copies {
    fn new(script: &Script) -> Self {
        let mut users = vec![Vec::new(); script.functions.len()];
        for (index, event) in script.events.iter().enumerate() {
            let mut waiting: Vec<usize> = event.calls.iter().copied().collect();
            while let Some(function) = waiting.pop() {
                if users[function].last() != Some(&index) {
                    users[function].push(index);
                    waiting.extend(&script.functions[function].calls);
                }
            }
        }
        for (users, function) in users.iter_mut().zip(&script.functions) {
            // What a function uses directly can belong to one that has several copies.
            let needs_copies = |id: &VarId| match script.variables[id.0].scope {
                Scope::Function(owner) => script.functions[owner.0].pauses,
                Scope::Returned | Scope::Passed => true,
                _ => false,
            };
            if !function.pauses && !function.places.iter().flat_map(|place| &place.parts).any(needs_copies) {
                users.truncate(1);
            }
            if users.is_empty() {
                users.push(0);
            }
        }
        let mut labels: Vec<String> = Vec::new();
        for event in &script.events {
            let label = label(&event.event);
            let numbered = (2..).map(|number| format!("{label} {number}"));
            let unique = std::iter::once(label.clone()).chain(numbered).find(|label| !labels.contains(label));
            labels.extend(unique);
        }
        Copies { events: users, labels }
    }

    /// The copy of a function that a script uses.
    fn copy(&self, function: usize, event: usize) -> usize {
        let events = &self.events[function];
        if events.contains(&event) { event } else { events[0] }
    }

    /// Goes behind the name of a function. Empty for its first copy.
    fn suffix(&self, function: usize, event: usize) -> String {
        if self.events[function][0] == event { String::new() } else { format!(" ({})", self.labels[event]) }
    }

    /// Goes in front of the names of the compiler's own variables of a script. Empty for the first script.
    fn owner(&self, event: usize) -> &str {
        if event == 0 { "" } else { &self.labels[event] }
    }
}

/// A short name for an event. Leaves out characters that mean something in the label of a custom block.
fn label(event: &Event) -> String {
    let text = match event {
        Event::Started => "started".into(),
        Event::Clicked => "clicked".into(),
        Event::Cloned => "cloned".into(),
        Event::KeyPressed(key) => format!("{key} key"),
        Event::Received(message) => message.clone(),
        Event::Backdrop(name) => format!("{name} backdrop"),
        Event::TimerAbove(_) => "timer".into(),
        Event::LoudnessAbove(_) => "loudness".into(),
        Event::Hat(hat) => hat.label.clone(),
    };
    let text: String = text.chars().filter(|c| c.is_alphanumeric() || " _-".contains(*c)).collect();
    if text.trim().is_empty() { "message".into() } else { text.trim().into() }
}

/// The Scratch variable for each variable. Those of functions have one for each copy, and the others are under 0.
fn create_variables(script: &Script, copies: &Copies, names: &mut Names) -> BTreeMap<(VarId, usize), VarRef> {
    let mut created = BTreeMap::new();
    let variables = || script.variables.iter().enumerate().map(|(index, variable)| (VarId(index), variable));
    // The ones that other scripts can see choose first, so that they keep the names they have in the source.
    for (id, variable) in variables() {
        let prefix = if variable.kept == Some(Kept::Cloud) { CLOUD } else { "" };
        let name = format!("{prefix}{}", variable.name);
        let reference = match variable.scope {
            Scope::Stage => {
                let id = variable_id(".", &name);
                VarRef { name, id, ty: variable.ty, is_list: variable.is_list }
            }
            Scope::TopLevel => names.create(&name, "script", variable.ty, variable.is_list),
            _ => continue,
        };
        if variable.is_enum {
            names.compiler.insert((format!("enum {}", id.0), Owner::Target), reference.clone());
        }
        created.insert((id, 0), reference);
    }
    for (id, variable) in variables() {
        if variable.scope == Scope::Returned {
            // Every script has its own, so that no other one can change what a function has just returned.
            for event in 0..copies.labels.len().max(1) {
                let owner = if event == 0 { "" } else { copies.owner(event) };
                let (name, ty, is_list) = (&variable.name, variable.ty, variable.is_list);
                let reference = names.typed(name, Owner::Event(event), owner, ty, is_list);
                created.insert((id, event), reference);
            }
        }
        if variable.scope == Scope::Passed {
            for event in 0..copies.labels.len() {
                let owner = if event == 0 { "script" } else { copies.owner(event) };
                let reference = names.create(&variable.name, owner, variable.ty, variable.is_list);
                // Scripts that never get here do not need theirs.
                names.compiler.insert((format!("passed {}", id.0), Owner::Event(event)), reference.clone());
                created.insert((id, event), reference);
            }
        }
        if let Scope::Event(event) = variable.scope {
            let owner = &copies.labels[event];
            let reference = names.create(&variable.name, owner, variable.ty, variable.is_list);
            created.insert((id, 0), reference);
        }
    }
    for (id, variable) in variables() {
        let Scope::Function(function) = variable.scope else { continue };
        let FunctionId(index) = function;
        let function = &script.functions[index];
        if !function.used {
            continue;
        }
        for event in &copies.events[index] {
            let owner = format!("{}{}{}", function.name, function.instance, copies.suffix(index, *event));
            // The script did not choose the names in the library or the stage, so it should not lose them either.
            let qualified = format!("{owner}.{}", variable.name);
            let name = if function.is_own() { &variable.name } else { &qualified };
            let reference = names.create(name, &owner, variable.ty, variable.is_list);
            created.insert((id, *event), reference);
        }
    }
    created
}

/// What a variable of the compiler belongs to. Two owners never share one, even if they have the same label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Owner {
    Target,
    /// A script, by position.
    Event(usize),
    /// A function, and the script that its copy is for.
    Function(usize, usize),
}

/// Hands out variable names that are unique within the target and the stage.
struct Names<'a> {
    target: &'a str,
    taken: BTreeSet<String>,
    created: Vec<VarRef>,
    /// The variables that the source has no name for, by purpose and owner.
    compiler: BTreeMap<(String, Owner), VarRef>,
}

impl Names<'_> {
    /// Uses `name` if it is free, else `owner.name`, else adds a number.
    fn create(&mut self, name: &str, owner: &str, ty: Type, is_list: bool) -> VarRef {
        let mut unique = name.to_owned();
        let mut attempt = 1;
        while self.taken.contains(&unique) {
            unique =
                if attempt == 1 { format!("{owner}.{name}") } else { format!("{owner}.{name}.{attempt}") };
            attempt += 1;
        }
        self.taken.insert(unique.clone());
        let variable = VarRef { id: variable_id(self.target, &unique), name: unique, ty, is_list };
        self.created.push(variable.clone());
        variable
    }

    /// A variable the source has no name for. The same purpose and owner always give the same variable. `purpose` is
    /// what the editor shows, and contains a space, which source names never do.
    fn compiler(&mut self, purpose: &str, owner: Owner, label: &str, is_list: bool) -> VarRef {
        self.typed(purpose, owner, label, Type::Num, is_list)
    }

    /// The same for something that can hold another type than a number.
    fn typed(&mut self, purpose: &str, owner: Owner, label: &str, ty: Type, is_list: bool) -> VarRef {
        debug_assert!(purpose.contains(' '));
        let key = (purpose.to_owned(), owner);
        if let Some(variable) = self.compiler.get(&key) {
            return variable.clone();
        }
        let name = if label.is_empty() { purpose.into() } else { format!("{label}.{purpose}") };
        let target = if self.target == "." { "stage" } else { self.target };
        let variable = self.create(&name, target, ty, is_list);
        self.compiler.insert(key, variable.clone());
        variable
    }
}

/// Predictable, so that sprites can refer to the stage's variables. The prefix keeps the variables of different
/// sprites apart, and keeps Scratch from confusing names such as `toString` with its own.
fn variable_id(target: &str, name: &str) -> String {
    format!("{target}:{name}")
}

/// What the identifiers of the variables for the values of messages start with. No target can have a variable with such an
/// identifier, because names in scripts never start with a digit.
const MESSAGE_VALUE: &str = "sent:";

/// The variables of the stage that bring the values of a message to its `on received` blocks. Scratch does not tell upper
/// and lower case apart in the name of a message.
fn message_values(message: &str, count: usize) -> Vec<VarRef> {
    let message = message.to_lowercase();
    let variables = (0..count).map(|index| VarRef {
        name: match count {
            1 => format!("message {message}"),
            _ => format!("message {message} {}", index + 1),
        },
        id: format!("{MESSAGE_VALUE}{index}:{message}"),
        ty: Type::Num,
        is_list: false,
    });
    variables.collect()
}

fn is_message_value(variable: &VarRef) -> bool {
    variable.id.strip_prefix(MESSAGE_VALUE).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// Scratch looks up custom blocks by label in a JavaScript object, where these names already mean something.
const JAVASCRIPT_NAMES: [&str; 7] = [
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
];

/// Labels for custom blocks, by function and copy. Scratch ignores argument types, so overloads that only differ there
/// need another name.
fn proccodes(script: &Script, copies: &Copies) -> BTreeMap<(usize, usize), String> {
    let mut result = BTreeMap::new();
    let mut taken: BTreeSet<String> = JAVASCRIPT_NAMES.iter().map(|name| (*name).into()).collect();
    for (index, function) in script.functions.iter().enumerate() {
        // Bindings and unused functions never become custom blocks, so they cannot clash.
        if matches!(function.body, FunctionBody::Binding(_)) || !function.used {
            continue;
        }
        for event in &copies.events[index] {
            let rest = format!(
                "{}{}{}",
                function.instance,
                copies.suffix(index, *event),
                " %s".repeat(function.params.len())
            );
            // The library, the stage and the script can each have one with this signature.
            let numbered = (2..).map(|number| format!("{} {number}", function.signature));
            let names = [function.name.clone(), function.signature.clone()].into_iter().chain(numbered);
            let mut proccodes = names.map(|name| format!("{name}{rest}"));
            let proccode = proccodes.find(|proccode| !taken.contains(proccode)).expect("the numbers go on");
            taken.insert(proccode.clone());
            result.insert((index, *event), proccode);
        }
    }
    result
}

/// The custom blocks that a value needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Calls {
    None,
    /// Only ones that compare or search. These change nothing, so they can wait for the others.
    Pure,
    /// Functions, which run in the order in which they are written.
    Functions,
}

/// What parameters stand for.
enum Params<'a> {
    /// The arguments of the custom block being defined.
    Own(&'a sema::Function),
    /// The values passed to a binding.
    Filled(Vec<Value>),
}

impl Params<'_> {
    fn value(&self, index: usize) -> Value {
        match self {
            Params::Own(function) => Value::Param(function.params[index].0.clone()),
            Params::Filled(values) => values[index].clone(),
        }
    }
}

struct Lowerer<'a> {
    script: &'a Script,
    copies: Copies,
    proccodes: BTreeMap<(usize, usize), String>,
    variables: BTreeMap<(VarId, usize), VarRef>,
    /// Where functions leave what they return. Only structs need more than the first one.
    results: Vec<VarRef>,
    names: Names<'a>,
    /// Custom blocks that look for a text or struct in a list, by list and script. Structs have several lists.
    searches: BTreeMap<(Vec<VarRef>, usize), Procedure>,
    /// Custom blocks that copy lists, by what they copy, where to, and script.
    copiers: BTreeMap<(Vec<VarRef>, Vec<VarRef>, usize), Procedure>,
    /// Custom blocks that find out whether two texts are the same, by script.
    comparisons: BTreeMap<usize, Procedure>,
    debugging: &'a Debugging<'a>,
    /// Custom blocks that look for mistakes and report them.
    checks: BTreeMap<Check, Procedure>,
    /// Where the current statement is, if the project looks for mistakes.
    place: Option<Span>,
    /// The script that the current code is for, by position.
    event: usize,
    function: Option<FunctionId>,
    next_temporary: usize,
    /// How many loops are around the current code.
    loops: usize,
    /// The ones that the current function uses.
    temporaries: BTreeSet<VarRef>,
    /// Blocks that set a temporary variable, held back until something needs it. They copy the arguments of bindings, and
    /// compare or search, which has to read variables after the calls of the statement.
    delayed: Vec<(VarRef, Vec<Block>)>,
    binding_nesting: usize,
    /// The custom blocks that a call to each function runs, without the ones for its arguments.
    calls: Vec<Calls>,
    /// The height and number of blocks that a call to each function turns into, if it needs no custom block.
    sizes: Vec<Option<(usize, usize)>>,
    /// Whether the calls in the values of the current statement are replaced by what the functions return.
    inlines: bool,
    /// Set when bindings expand to too many blocks, with the function that does it. The result is then thrown away.
    too_large: Option<(Diagnostic, Option<FunctionId>)>,
}

impl Lowerer<'_> {
    fn variable(&self, id: VarId) -> VarRef {
        let copy = match self.script.variables[id.0].scope {
            Scope::Function(function) => self.copies.copy(function.0, self.event),
            Scope::Returned | Scope::Passed => self.event,
            _ => 0,
        };
        self.variables[&(id, copy)].clone()
    }

    fn variables(&self, ids: &[VarId]) -> Vec<VarRef> {
        ids.iter().map(|id| self.variable(*id)).collect()
    }

    fn call(&mut self, call: &Call, mut args: Vec<Value>, out: &mut Vec<Block>) -> Block {
        let FunctionId(function) = call.function;
        let given = call.places.iter().flat_map(|place| &place.parts).map(|id| self.variable(*id)).collect();
        let mut passed = Vec::new();
        for (own, other) in &call.passed {
            let (own, other) = (self.variable(*own), self.variable(*other));
            let mut copy = |from: &VarRef, to: &VarRef| match from.is_list {
                true => self.copy_lists(std::slice::from_ref(from), std::slice::from_ref(to)),
                false => Block::Set(to.clone(), Value::Variable(from.clone())),
            };
            let (before, after) = (copy(&own, &other), copy(&other, &own));
            passed.push(Passed { own, other, before, after });
        }
        // The arguments are read after the copying.
        let others: Vec<VarRef> = passed.iter().map(|passed| passed.other.clone()).collect();
        args.iter_mut().for_each(|arg| self.keep(arg, &others, out));
        self.check_call(call, &mut args, out);
        let proccode = self.proccodes[&(function, self.copies.copy(function, self.event))].clone();
        Block::Call { proccode, args, uses: Uses { given, passed, ..Uses::default() } }
    }

    /// Copies the values that came with a message, because the next one with this name has others.
    fn received(&mut self, event: &sema::EventScript) -> Vec<Block> {
        let Event::Received(message) = &event.event else { return Vec::new() };
        let params = self.variables(&event.params);
        let values = message_values(message, params.len());
        params
            .into_iter()
            .zip(values)
            .map(|(param, value)| Block::Set(param, Value::Variable(value)))
            .collect()
    }

    fn statements(&mut self, statements: &[Stmt], params: &Params) -> Vec<Block> {
        let mut out = Vec::new();
        for statement in statements {
            // Nothing keeps a temporary beyond its own statement.
            self.next_temporary = 0;
            self.statement(statement, params, &mut out);
            if ends_script(out.last()) {
                // The rest cannot run, and Scratch has no way to attach blocks below a stop block.
                break;
            }
        }
        out
    }

    fn statement(&mut self, statement: &Stmt, params: &Params, out: &mut Vec<Block>) {
        self.inlines = false;
        self.inlines = self.can_inline(statement);
        match statement {
            Stmt::Set(variables, value, _) => {
                let variables = self.variables(variables);
                if let Some((condition, sides)) = choice(value.into()) {
                    self.choose(condition, sides, &variables, params, out);
                    return;
                }
                let values = self.last_operand(value, params, out);
                self.write_together(&variables, values, out, Block::Set);
            }
            Stmt::Store(stored) => self.store(stored, params, out),
            Stmt::Change(variable, value, _) => {
                let value = self.last_expr(value, params, out);
                out.push(Block::Change(self.variable(*variable), value));
            }
            Stmt::Fill(lists, items) => {
                let lists = self.variables(lists);
                out.extend(lists.iter().cloned().map(Block::Clear));
                // They are worked out one after the other.
                for item in items {
                    let values = self.last_operand(item, params, out);
                    self.write_together(&lists, values, out, Block::Append);
                }
            }
            Stmt::Add(lists, value) => {
                let values = self.last_operand(value, params, out);
                let lists = self.variables(lists);
                self.write_together(&lists, values, out, Block::Append);
            }
            Stmt::Insert(lists, index, value) | Stmt::Replace(lists, index, value) => {
                let check = if matches!(statement, Stmt::Insert(..)) { Check::Insert } else { Check::Item };
                let index = self.checked_index(check, index, lists, params, out);
                let lists = self.variables(lists);
                let position = self.shared_position(index, &lists, true);
                let values = self.last_operand(value, params, out);
                self.write_together(&lists, values, out, |list, value| match statement {
                    Stmt::Insert(..) => Block::Insert(list, position.clone(), value),
                    _ => Block::Replace(list, position.clone(), value),
                });
            }
            Stmt::Update(list, index, op, value) => {
                let index = self.checked_index(Check::Item, index, &[*list], params, out);
                let mut position = position(index);
                if contains_hook(&position, &|_| true) || size(&position).1 > MAX_COPIED_BLOCKS {
                    // A reporter such as `random` can differ each time it runs, but this is one item.
                    position = self.reusable(position);
                }
                let mut value = self.expr(value, params, out);
                if matches!(op, BinaryOp::Divide | BinaryOp::Modulo) {
                    value = self.checked_divisor(value);
                }
                self.release_all(out);
                let is_text = self.script.variables[list.0].ty == Type::Str;
                let list = self.variable(*list);
                let current = Value::Item(list.clone(), Box::new(position.clone()));
                let changed = if is_text {
                    operator(Operator::Join, current, value)
                } else {
                    binary(*op, current, value)
                };
                out.push(Block::Replace(list, position, changed));
            }
            Stmt::Remove(lists, index) => {
                let index = self.checked_index(Check::Item, index, lists, params, out);
                let lists = self.variables(lists);
                let position = self.shared_position(index, &lists, true);
                self.release_all(out);
                out.extend(lists.into_iter().map(|list| Block::Remove(list, position.clone())));
            }
            Stmt::Show(ids, is_shown) => {
                out.extend(self.variables(ids).into_iter().map(|variable| Block::Show(variable, *is_shown)));
            }
            Stmt::Print(line) => {
                let line = self.last_expr(line, params, out);
                out.extend(debugging::print(line));
            }
            Stmt::Fail(text, span) => {
                let text = text.as_ref().map(|text| self.last_expr(text, params, out));
                let report = self.fail(text, *span);
                out.push(report);
            }
            Stmt::At(span) => self.place = Some(*span),
            Stmt::Send { message, values, call } => {
                let values = self.operands(values, params, out);
                self.release_all(out);
                let variables = message_values(message, values.len());
                self.write_together(&variables, values, out, Block::Set);
                // Nothing can run in between, so whoever gets the message finds these values.
                self.statement(&Stmt::Call(call.clone()), params, out);
            }
            Stmt::Call(call) => {
                let args = self.operands(&call.args, params, out);
                match &self.script.functions[call.function.0].body {
                    FunctionBody::Binding(hook) => {
                        let hook = self.binding(hook, args, call.span, out);
                        self.release_all(out);
                        out.push(Block::Hook(hook));
                    }
                    FunctionBody::Block { .. } => {
                        self.release_all(out);
                        self.before(&call.before, params, out);
                        let call = self.call(call, args, out);
                        out.push(call);
                    }
                }
            }
            Stmt::Hook(hook) => {
                let hook = self.hook(hook, params, out);
                self.release_all(out);
                out.push(Block::Hook(hook));
            }
            Stmt::Break => out.push(Block::Jump(Jump::Break)),
            Stmt::Continue => out.push(Block::Jump(Jump::Continue)),
            Stmt::Return(value) => {
                if let Some(value) = value
                    && let Some((condition, sides)) = choice(value.into())
                {
                    let count = self.script.functions[self.function.expect("only these return").0].results;
                    let results = self.results(count);
                    self.choose(condition, sides, &results, params, out);
                } else if let Some(value) = value {
                    let values = self.last_operand(value, params, out);
                    let results = self.results(values.len());
                    self.write_together(&results, values, out, Block::Set);
                }
                out.push(Block::Stop);
            }
            Stmt::If(condition, body, otherwise) => {
                let condition = self.last_expr(condition, params, out);
                let known = fold::known_bool(&condition);
                let mut lower = |branch, runs: bool| match runs {
                    true => self.statements(branch, params),
                    false => Vec::new(),
                };
                let mut body = lower(body, known != Some(false));
                let mut otherwise = lower(otherwise, known != Some(true));
                match known {
                    // Nothing fits below a block that ends the script, so that one stays in its `if`.
                    Some(true) if !never_finishes(&body) => out.append(&mut body),
                    Some(false) if !never_finishes(&otherwise) => out.append(&mut otherwise),
                    _ => out.push(Block::If(condition, body, otherwise)),
                }
            }
            Stmt::While(condition, body) => self.repeat(condition, body, None, None, params, out),
            Stmt::Repeat(count, body) => {
                let count = self.last_expr(count, params, out);
                let body = self.round(body, params);
                out.push(Block::Repeat(count, body));
            }
            Stmt::WaitUntil(condition) => {
                let mut calls = Vec::new();
                let condition = self.last_expr(condition, params, &mut calls);
                if calls.is_empty() {
                    let inputs = vec![("CONDITION".into(), HookInput::Value(Type::Bool, condition))];
                    out.push(Block::Hook(HookBlock { opcode: "control_wait_until".into(), inputs }));
                } else {
                    // The block for waiting has no room for these, and they have to run before each check.
                    out.extend(calls.iter().cloned());
                    out.push(Block::RepeatUntil(condition, calls));
                }
            }
            Stmt::For { start, condition, step, body, is_own } => {
                let counter = self.counter(start, condition, step, *is_own);
                self.statement(start, params, out);
                self.next_temporary = 0;
                self.repeat(condition, body, Some(step), counter, params, out);
            }
        }
    }

    /// How often a `for` loop runs, if that is clear from the numbers in it.
    fn counter(&self, start: &Stmt, condition: &Expr, step: &Stmt, is_own: bool) -> Option<Counter> {
        let Stmt::Set(variables, Operand::One(first), _) = start else { return None };
        let id = &variables[0];
        if !matches!(self.script.variables[id.0].scope, Scope::Event(_) | Scope::Function(_)) {
            // Other scripts and functions could change it.
            return None;
        }
        let is_counter = |expr: &Expr| matches!(expr, Expr::Variable(other) if other == id);
        let step = match step {
            Stmt::Change(other, step, _) if other == id => written_number(step)?,
            Stmt::Set(other, Operand::One(Expr::Binary(op, left, right)), _)
                if other[0] == *id && is_counter(left) =>
            {
                match op {
                    BinaryOp::Add => written_number(right)?,
                    BinaryOp::Subtract => -written_number(right)?,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let Expr::Binary(op, left, last) = condition else { return None };
        if !is_counter(left) {
            return None;
        }
        let rounds = rounds(written_number(first)?, *op, written_number(last)?, step)?;
        Some(Counter { variable: self.variable(*id), rounds, is_own })
    }

    /// A loop that runs `body` and then `step` while `condition` holds.
    fn repeat(
        &mut self,
        condition: &Expr,
        body: &[Stmt],
        step: Option<&Stmt>,
        counter: Option<Counter>,
        params: &Params,
        out: &mut Vec<Block>,
    ) {
        let mut calls = Vec::new();
        let is_endless = matches!(condition, Expr::Bool(true));
        self.inlines = false;
        self.inlines = self.can_inline_all(&[condition.into()]);
        let mut until = not(self.last_expr(condition, params, &mut calls));
        if fold::known_bool(&until) == Some(true) {
            // There is no first round.
            out.append(&mut calls);
            return;
        }
        let place = self.place;
        let mut body = self.round(body, params);
        self.place = place;
        let breaks = has_jump(Jump::Break, &body);
        let counter = counter.filter(|counter| !breaks && !changes(&body, &counter.variable));
        if let Some(Counter { variable, is_own: true, rounds }) = &counter {
            let mut used = BTreeSet::new();
            collect_used(&body, &mut used);
            if !used.contains(variable) {
                // Only the number of rounds matters, so the variable does not need its first value or the others.
                out.pop();
                out.push(Block::Repeat(Value::Number(f64::from(*rounds)), body));
                return;
            }
        }
        if let Some(step) = step.filter(|_| !ends_script(body.last())) {
            self.next_temporary = 0;
            self.statement(step, params, &mut body);
        }
        if let Some(Counter { rounds, .. }) = counter {
            out.push(Block::Repeat(Value::Number(f64::from(rounds)), body));
            return;
        }
        if !ends_script(body.last()) {
            // The calls in the condition have to run again before each check.
            body.extend(calls.iter().cloned());
        }
        out.append(&mut calls);
        if breaks {
            let state = self.loop_state();
            let is_left = has_jumped(Jump::Break, &state);
            body = skip_after(Jump::Break, body, &is_left, &mut false);
            body = replace_jumps(Jump::Break, body, Some(&state));
            until = if is_endless { is_left } else { operator(Operator::Or, is_left, until) };
            out.push(Block::Set(state, Value::Text(String::new())));
        }
        out.push(Block::RepeatUntil(until, body));
    }

    /// The body of a loop, where only a `break` is still a jump.
    fn round(&mut self, body: &[Stmt], params: &Params) -> Vec<Block> {
        self.loops += 1;
        let mut body = self.statements(body, params);
        self.loops -= 1;
        if has_jump(Jump::Continue, &body) {
            let state = self.loop_state();
            let mut is_checked = false;
            body = skip_after(Jump::Continue, body, &has_jumped(Jump::Continue, &state), &mut is_checked);
            body = replace_jumps(Jump::Continue, body, is_checked.then_some(&state));
            if is_checked {
                body.insert(0, Block::Set(state, Value::Text(String::new())));
            }
        }
        body
    }

    /// Runs what a value or call needs first. Whatever else the statement needs is not affected.
    fn before(&mut self, statements: &[Stmt], params: &Params, out: &mut Vec<Block>) {
        for statement in statements {
            let (inlines, delayed) = (self.inlines, std::mem::take(&mut self.delayed));
            self.statement(statement, params, out);
            (self.inlines, self.delayed) = (inlines, delayed);
        }
    }

    /// The variable that says how the current round of a loop ended. The loops inside it have their own.
    fn loop_state(&mut self) -> VarRef {
        self.own_variable(&format!("loop {}", self.loops + 1))
    }

    /// Whether two values are the same text. Scratch's own block for this ignores upper and lower case, and takes "07"
    /// and "7" for the same number.
    fn same_text(&mut self, left: Value, right: Value) -> Value {
        if let (Value::Text(left), Value::Text(right)) = (&left, &right) {
            return literal_bool(left == right);
        }
        let has_no_case = |value: &Value| match value {
            Value::Text(text) => is_caseless(text),
            Value::Number(number) | Value::Computed(number) => is_caseless(&number_text(*number)),
            _ => false,
        };
        if has_no_case(&left) || has_no_case(&right) {
            return same_value(left, right, Type::Str);
        }
        let (proccode, _) = self.comparison();
        self.hold_back(Block::Call { proccode, args: vec![left, right], uses: Uses::default() })
    }

    /// Returns the result of a custom block that changes nothing, and so does not have to run yet.
    fn hold_back(&mut self, call: Block) -> Value {
        let temporary = self.temporary();
        let keep = Block::Set(temporary.clone(), Value::Variable(self.results[0].clone()));
        self.delayed.push((temporary.clone(), vec![call, keep]));
        Value::Variable(temporary)
    }

    /// The custom block that compares two texts, and whether its last call found that they are the same. The second
    /// only works where the first text is an argument called `text`.
    fn comparison(&mut self) -> (String, Value) {
        let owner = Owner::Event(self.event);
        let label = self.copies.owner(self.event);
        let at = self.names.compiler("letter number", owner, label, false);
        let place = self.names.compiler("place in alphabet", owner, label, false);
        let param = |name: &str| Value::Param(name.into());
        let here = || Value::Variable(at.clone());
        let text = |value| HookInput::Value(Type::Str, value);
        let length = reporter("operator_length", vec![("STRING", text(param("text")))]);
        // It only gets past the last letter if all of them are the same.
        let is_past_end = operator(Operator::Greater, here(), length);
        if let Some(procedure) = self.comparisons.get(&self.event) {
            return (procedure.proccode.clone(), is_past_end);
        }
        let letters::Lists { letters, before, after, .. } = letters::lists();
        let letter = |name: &str| {
            let number = HookInput::Value(Type::Num, here());
            reporter("operator_letter_of", vec![("LETTER", number), ("STRING", text(param(name)))])
        };
        // 1 for a lower case letter, and else 0. See `letters`.
        let case = |name: &str| {
            let part = |list: &VarRef| Value::Item(list.clone(), Box::new(Value::Variable(place.clone())));
            let end = operator(Operator::Join, letter(name), part(&after));
            let menu = HookInput::Menu {
                opcode: "sensing_of_object_menu".into(),
                shown: String::new(),
                value: operator(Operator::Join, part(&before), end),
                is_number: false,
            };
            let property = HookInput::Field(Value::Text("costume #".into()));
            reporter("sensing_of", vec![("PROPERTY", property), ("OBJECT", menu)])
        };
        // The letters can differ even if the texts do not for Scratch, because of the two small sigmas in Greek.
        let is_same = operator(
            Operator::And,
            operator(Operator::Equal, letter("text"), letter("other")),
            operator(Operator::Equal, case("text"), case("other")),
        );
        let find_place =
            || Block::Set(place.clone(), Value::Position(letters.clone(), Box::new(letter("text"))));
        let compare_letters = vec![
            Block::Set(at.clone(), Value::Number(1.0)),
            find_place(),
            Block::RepeatUntil(
                operator(Operator::Or, is_past_end.clone(), not(is_same)),
                vec![Block::Change(at.clone(), Value::Number(1.0)), find_place()],
            ),
        ];
        let may_be_same = same_value(param("text"), param("other"), Type::Str);
        let body = vec![
            Block::Set(at.clone(), Value::Number(0.0)),
            Block::If(may_be_same, compare_letters, Vec::new()),
            Block::Set(self.results[0].clone(), is_past_end.clone()),
        ];
        // Long texts can take so long that Scratch lets other scripts run, so scripts cannot share this.
        let suffix = match self.comparisons.is_empty() {
            true => String::new(),
            false => format!(" ({})", self.copies.labels[self.event]),
        };
        let proccode = format!("%s is the same text as %s{suffix}");
        let params = vec!["text".into(), "other".into()];
        let procedure = Procedure { proccode: proccode.clone(), params, body, warp: true };
        self.comparisons.insert(self.event, procedure);
        (proccode, is_past_end)
    }

    /// The position of the first item with these values, one for each list, or 0.
    fn search_exactly(&mut self, lists: &[VarId], mut values: Vec<Value>) -> Value {
        match lists {
            [list] => self.search(self.variable(*list), values.swap_remove(0)),
            _ => self.search_struct(lists, values),
        }
    }

    /// The position of the first item that is the same text as `value`, or 0. Scratch's own block for this takes some
    /// different texts for the same, so it only gives the place to start looking.
    fn search(&mut self, list: VarRef, value: Value) -> Value {
        let owner = Owner::Event(self.event);
        let at = self.names.compiler("found position", owner, self.copies.owner(self.event), false);
        let result = self.results[0].clone();
        let key = (vec![list.clone()], self.event);
        if !self.searches.contains_key(&key) {
            let suffix = self.search_suffix(&key.0);
            let (proccode, is_found) = self.comparison();
            let param = || Value::Param("text".into());
            let here = || Value::Variable(at.clone());
            let item = Value::Item(list.clone(), Box::new(here()));
            let is_past_end = || operator(Operator::Greater, here(), Value::Length(list.clone()));
            let compare = Block::Call { proccode, args: vec![param(), item], uses: Uses::default() };
            let next = operator(Operator::Add, here(), Value::Number(1.0));
            let look = vec![
                compare.clone(),
                Block::RepeatUntil(
                    operator(Operator::Or, is_past_end(), is_found),
                    vec![Block::Set(at.clone(), next), compare],
                ),
                Block::If(is_past_end(), vec![Block::Set(at.clone(), Value::Number(0.0))], Vec::new()),
            ];
            let body = vec![
                Block::Set(at.clone(), Value::Position(list.clone(), Box::new(param()))),
                Block::If(operator(Operator::Greater, here(), Value::Number(0.0)), look, Vec::new()),
                Block::Set(result.clone(), here()),
            ];
            let proccode = format!("position of %s in {}{suffix}", list.name);
            let procedure = Procedure { proccode, params: vec!["text".into()], body, warp: true };
            self.searches.insert(key.clone(), procedure);
        }
        self.call_search(&key, vec![value])
    }

    /// The same for a struct, whose values are in a list each. An item is only the right one if all of them are equal.
    fn search_struct(&mut self, ids: &[VarId], values: Vec<Value>) -> Value {
        let owner = Owner::Event(self.event);
        let at = self.names.compiler("found position", owner, self.copies.owner(self.event), false);
        let result = self.results[0].clone();
        let lists = self.variables(ids);
        let key = (lists.clone(), self.event);
        if !self.searches.contains_key(&key) {
            let script = self.script;
            // Called `enemies.pos.x` in the script. That is the part `pos.x` of the list `enemies`, or the part `x` if
            // this only looks for the field `pos`.
            let names: Vec<&str> = ids.iter().map(|id| script.variables[id.0].name.as_str()).collect();
            let name = shared_path(&names);
            let params: Vec<String> = names.iter().map(|part| part[name.len() + 1..].into()).collect();
            let types: Vec<Type> = ids.iter().map(|id| script.variables[id.0].ty).collect();
            let here = || Value::Variable(at.clone());
            let part = |index: usize| {
                let item = Value::Item(lists[index].clone(), Box::new(here()));
                (Value::Param(params[index].clone()), item)
            };
            // Ignores upper and lower case, but is much faster than comparing the letters.
            let may_be_same = all((0..lists.len())
                .map(|index| {
                    let (param, item) = part(index);
                    same_value(param, item, types[index])
                })
                .collect());
            let is_past_end = || operator(Operator::Greater, here(), Value::Length(lists[0].clone()));
            let next = Block::Change(at.clone(), Value::Number(1.0));
            let texts: Vec<usize> = (0..lists.len()).filter(|index| types[*index] == Type::Str).collect();
            let mut body = vec![Block::Set(at.clone(), Value::Number(1.0))];
            if texts.is_empty() {
                let is_over = operator(Operator::Or, is_past_end(), may_be_same);
                body.push(Block::RepeatUntil(is_over, vec![next]));
            } else {
                let (proccode, _) = self.comparison();
                let is_same = || Value::Variable(result.clone());
                let mut round = vec![Block::Set(result.clone(), may_be_same)];
                for index in texts {
                    let (param, item) = part(index);
                    let compare = Block::Call {
                        proccode: proccode.clone(),
                        args: vec![param, item],
                        uses: Uses::default(),
                    };
                    round.push(Block::If(is_same(), vec![compare], Vec::new()));
                }
                round.push(Block::If(not(is_same()), vec![next], Vec::new()));
                body.push(Block::Set(result.clone(), literal_bool(false)));
                body.push(Block::RepeatUntil(operator(Operator::Or, is_past_end(), is_same()), round));
            }
            body.push(Block::If(is_past_end(), vec![Block::Set(at.clone(), Value::Number(0.0))], Vec::new()));
            body.push(Block::Set(result.clone(), here()));
            let slots = vec!["%s"; params.len()].join(" ");
            let label = format!("position of {slots} in {name}{}", self.search_suffix(&lists));
            // Functions can have lists with the same name.
            let numbered = (2..).map(|number| format!("{label} {number}"));
            let is_free = |label: &String| !self.searches.values().any(|other| other.proccode == *label);
            let proccode = std::iter::once(label.clone()).chain(numbered).find(is_free);
            let proccode = proccode.expect("there are enough numbers");
            self.searches.insert(key.clone(), Procedure { proccode, params, body, warp: true });
        }
        self.call_search(&key, values)
    }

    /// Goes behind the name of a custom block that looks into these lists. Long lists can take so long that Scratch lets
    /// other scripts run, so scripts cannot share one.
    fn search_suffix(&self, lists: &[VarRef]) -> String {
        let is_first = !self.searches.keys().any(|(other, _)| other == lists);
        if is_first { String::new() } else { format!(" ({})", self.copies.labels[self.event]) }
    }

    /// Runs one of these custom blocks. Returns the position that it finds, or 0.
    fn call_search(&mut self, key: &(Vec<VarRef>, usize), args: Vec<Value>) -> Value {
        let proccode = self.searches[key].proccode.clone();
        let uses = Uses { given: key.0.clone(), ..Uses::default() };
        self.hold_back(Block::Call { proccode, args, uses })
    }

    /// Like `expr`, for the last value a statement needs before its own block.
    fn last_expr(&mut self, expr: &Expr, params: &Params, out: &mut Vec<Block>) -> Value {
        let value = self.expr(expr, params, out);
        self.release_all(out);
        value
    }

    /// The same for something that can be a struct. Returns its single values.
    fn last_operand(&mut self, operand: &Operand, params: &Params, out: &mut Vec<Block>) -> Vec<Value> {
        let values = match operand {
            Operand::One(_) => self.operand(operand, params, out),
            Operand::Struct(value) => self.struct_values(value, true, params, out),
        };
        self.release_all(out);
        values
    }

    /// The variables that a function leaves this many values in.
    fn results(&mut self, count: usize) -> Vec<VarRef> {
        while self.results.len() < count {
            let purpose = format!("return value {}", self.results.len() + 1);
            self.results.push(self.names.compiler(&purpose, Owner::Target, "", false));
        }
        self.results[..count].to_vec()
    }

    /// Adds a block for each part of a struct. They follow each other directly, so that no other script can see a
    /// struct that is only half changed.
    fn write_together(
        &mut self,
        targets: &[VarRef],
        mut values: Vec<Value>,
        out: &mut Vec<Block>,
        block: impl Fn(VarRef, Value) -> Block,
    ) {
        debug_assert_eq!(targets.len(), values.len());
        for (index, value) in values.iter_mut().enumerate() {
            self.keep(value, &targets[..index], out);
        }
        for (target, value) in targets.iter().zip(values) {
            // Often only some of the values in a struct change.
            let is_same = matches!(&value, Value::Variable(variable) if variable == target);
            if !is_same || targets.len() == 1 {
                out.push(block(target.clone(), value));
            }
        }
    }

    /// Works out a value early if it would be different once the blocks before it have changed these, or if it would
    /// let other scripts run between them.
    fn keep(&mut self, value: &mut Value, changed: &[VarRef], out: &mut Vec<Block>) {
        if changed.is_empty() {
            return;
        }
        let mut reads = BTreeSet::new();
        collect_reads(value, &mut reads);
        let is_changed = changed.iter().any(|target| reads.contains(target));
        if is_changed || contains_hook(value, &|hook| blocks::pauses(&hook.opcode)) {
            let temporary = self.temporary();
            let value = std::mem::replace(value, Value::Variable(temporary.clone()));
            out.push(Block::Set(temporary, value));
        }
    }

    /// Sets a struct with lists in it. As with others, all of it is worked out from what was there before.
    fn store(&mut self, stored: &[Stored], params: &Params, out: &mut Vec<Block>) {
        // The values of each part. For lists, these are the ones of all items.
        let mut values = Vec::new();
        for Stored { value, .. } in stored {
            values.push(match value {
                Source::Value(value) => self.operand(value, params, out),
                Source::Items(items) => self.operands(items, params, out),
                Source::List(_) => Vec::new(),
            });
        }
        self.release_all(out);
        let mut changed: Vec<VarRef> = Vec::new();
        let mut writes = Vec::new();
        let mut kept_lists = 0;
        for (Stored { ids, value }, values) in stored.iter().zip(values) {
            let targets = self.variables(ids);
            match value {
                Source::Value(_) => {
                    for (target, mut value) in targets.into_iter().zip(values) {
                        self.keep(&mut value, &changed, out);
                        if !matches!(&value, Value::Variable(variable) if *variable == target) {
                            changed.push(target.clone());
                            writes.push(Block::Set(target, value));
                        }
                    }
                }
                Source::Items(_) => {
                    changed.extend(targets.iter().cloned());
                    writes.extend(targets.iter().cloned().map(Block::Clear));
                    for (mut value, target) in values.into_iter().zip(targets.iter().cycle()) {
                        self.keep(&mut value, &changed, out);
                        writes.push(Block::Append(target.clone(), value));
                    }
                }
                Source::List(sources) => {
                    let sources = self.variables(sources);
                    if sources == targets {
                        continue;
                    }
                    if sources.iter().any(|source| changed.contains(source)) {
                        let label = self.copies.owner(self.event).to_owned();
                        let mut kept = Vec::new();
                        for _ in &sources {
                            kept_lists += 1;
                            let purpose = format!("copied list {kept_lists}");
                            let owner = Owner::Event(self.event);
                            kept.push(self.names.compiler(&purpose, owner, &label, true));
                        }
                        out.push(self.copy_lists(&sources, &kept));
                        writes.push(self.copy_lists(&kept, &targets));
                        writes.extend(kept.into_iter().map(Block::Clear));
                    } else {
                        writes.push(self.copy_lists(&sources, &targets));
                    }
                    changed.extend(targets);
                }
            }
        }
        out.append(&mut writes);
    }

    /// A call to the custom block that replaces everything in some lists by what is in others. They belong together, so
    /// the others are equally long.
    fn copy_lists(&mut self, from: &[VarRef], to: &[VarRef]) -> Block {
        let key = (from.to_vec(), to.to_vec(), self.event);
        if !self.copiers.contains_key(&key) {
            let owner = Owner::Event(self.event);
            let at = self.names.compiler("copied position", owner, self.copies.owner(self.event), false);
            let here = || Value::Variable(at.clone());
            let mut body: Vec<Block> = to.iter().cloned().map(Block::Clear).collect();
            body.push(Block::Set(at.clone(), Value::Number(1.0)));
            let mut round: Vec<Block> = Vec::new();
            for (from, to) in from.iter().zip(to) {
                round.push(Block::Append(to.clone(), Value::Item(from.clone(), Box::new(here()))));
            }
            round.push(Block::Change(at.clone(), Value::Number(1.0)));
            let is_past_end = operator(Operator::Greater, here(), Value::Length(from[0].clone()));
            body.push(Block::RepeatUntil(is_past_end, round));
            let name = |lists: &[VarRef]| match lists {
                [list] => list.name.clone(),
                _ => shared_path(&lists.iter().map(|list| list.name.as_str()).collect::<Vec<_>>()).to_owned(),
            };
            // Like for searches, scripts cannot share one.
            let is_first = !self.copiers.keys().any(|(other, target, _)| other == from && target == to);
            let suffix =
                if is_first { String::new() } else { format!(" ({})", self.copies.labels[self.event]) };
            let label = format!("copy {} to {}{suffix}", name(from), name(to));
            let numbered = (2..).map(|number| format!("{label} {number}"));
            let is_free = |label: &String| !self.copiers.values().any(|other| other.proccode == *label);
            let proccode = std::iter::once(label.clone()).chain(numbered).find(is_free);
            let proccode = proccode.expect("there are enough numbers");
            self.copiers.insert(key.clone(), Procedure { proccode, params: Vec::new(), body, warp: true });
        }
        let proccode = self.copiers[&key].proccode.clone();
        let uses = Uses { given: key.0, filled: key.1, ..Uses::default() };
        Block::Call { proccode, args: Vec::new(), uses }
    }

    fn release_all(&mut self, out: &mut Vec<Block>) {
        out.extend(self.delayed.drain(..).flat_map(|(_, blocks)| blocks));
    }

    /// Adds the held back blocks that a call with these arguments needs.
    fn release_for(&mut self, args: &[Value], out: &mut Vec<Block>) {
        let mut reads = BTreeSet::new();
        args.iter().for_each(|arg| collect_reads(arg, &mut reads));
        self.release_read(reads, out);
    }

    /// Adds the held back blocks that set what is among `reads`, and the ones those need.
    fn release_read(&mut self, mut reads: BTreeSet<VarRef>, out: &mut Vec<Block>) {
        // They can only use the ones before them.
        for (variable, blocks) in self.delayed.iter().rev() {
            if reads.contains(variable) {
                collect_used(blocks, &mut reads);
            }
        }
        for (variable, blocks) in std::mem::take(&mut self.delayed) {
            if reads.contains(&variable) {
                out.extend(blocks);
            } else {
                self.delayed.push((variable, blocks));
            }
        }
    }

    /// The single values of these, one after the other.
    fn operands(&mut self, operands: &[Operand], params: &Params, out: &mut Vec<Block>) -> Vec<Value> {
        operands.iter().flat_map(|operand| self.operand(operand, params, out)).collect()
    }

    fn operand(&mut self, operand: &Operand, params: &Params, out: &mut Vec<Block>) -> Vec<Value> {
        match operand {
            Operand::One(expr) => vec![self.expr(expr, params, out)],
            Operand::Struct(value) => self.struct_values(value, false, params, out),
        }
    }

    /// Like `expr`, for each part of a struct. `is_last` is for the last value a statement needs before its own block.
    fn struct_values(
        &mut self,
        value: &StructValue,
        is_last: bool,
        params: &Params,
        out: &mut Vec<Block>,
    ) -> Vec<Value> {
        match value {
            StructValue::Variables(variables) => {
                self.variables(variables).into_iter().map(Value::Variable).collect()
            }
            StructValue::Item(lists, index) => {
                let index = self.checked_index(Check::Item, index, lists, params, out);
                let lists = self.variables(lists);
                let position = self.shared_position(index, &lists, false);
                lists.into_iter().map(|list| Value::Item(list, Box::new(position.clone()))).collect()
            }
            StructValue::Params(range) => range.clone().map(|index| params.value(index)).collect(),
            StructValue::New(fields, order) => {
                let mut values = vec![Vec::new(); fields.len()];
                for field in order {
                    values[*field] = self.operand(&fields[*field], params, out);
                }
                values.concat()
            }
            StructValue::Part(value, range) => {
                self.struct_values(value, is_last, params, out)[range.clone()].to_vec()
            }
            StructValue::After(statements, value) => {
                self.before(statements, params, out);
                let values = self.struct_values(value, is_last, params, out);
                values.into_iter().map(|value| self.read_now(value, out)).collect()
            }
            StructValue::Choose(condition, yes, no) => {
                let count = self.width(value);
                self.chosen(condition, [Piece::Struct(yes), Piece::Struct(no)], count, params, out)
            }
            StructValue::Call(call) => {
                let args = self.operands(&call.args, params, out);
                let script = self.script;
                let function = &script.functions[call.function.0];
                if self.inlines {
                    return self.inlined(function, args, out);
                }
                self.release_for(&args, out);
                self.before(&call.before, params, out);
                let call = self.call(call, args, out);
                out.push(call);
                let results = self.results(function.results);
                if is_last && self.delayed.is_empty() {
                    // Nothing else can run before these are read.
                    return results.into_iter().map(Value::Variable).collect();
                }
                let copies = results.into_iter().map(|result| {
                    let temporary = self.temporary();
                    out.push(Block::Set(temporary.clone(), Value::Variable(result)));
                    Value::Variable(temporary)
                });
                copies.collect()
            }
        }
    }

    /// Returns the value of `expr`, after adding any calls it needs to `out`.
    fn expr(&mut self, expr: &Expr, params: &Params, out: &mut Vec<Block>) -> Value {
        match expr {
            Expr::Number(value) => Value::Number(*value),
            Expr::Text(text) => Value::Text(text.clone()),
            Expr::Bool(value) => literal_bool(*value),
            Expr::Variable(variable) => Value::Variable(self.variable(*variable)),
            Expr::Param(index) => params.value(*index),
            Expr::Part(value, index) => self.struct_values(value, false, params, out).swap_remove(*index),
            Expr::Call(call) => {
                let args = self.operands(&call.args, params, out);
                let script = self.script;
                let function = &script.functions[call.function.0];
                match &function.body {
                    FunctionBody::Binding(hook) => fold::hook(self.binding(hook, args, call.span, out)),
                    FunctionBody::Block { .. } if self.inlines => {
                        self.inlined(function, args, out).swap_remove(0)
                    }
                    FunctionBody::Block { .. } if function.is_text_search() => {
                        let search = self.call(call, args, out);
                        self.hold_back(search)
                    }
                    FunctionBody::Block { .. } => {
                        self.release_for(&args, out);
                        self.before(&call.before, params, out);
                        let call = self.call(call, args, out);
                        out.push(call);
                        let temporary = self.temporary();
                        out.push(Block::Set(temporary.clone(), Value::Variable(self.results[0].clone())));
                        Value::Variable(temporary)
                    }
                }
            }
            Expr::Hook(hook) => fold::hook(self.hook(hook, params, out)),
            Expr::Negate(operand) => {
                let operand = self.expr(operand, params, out);
                operator(Operator::Subtract, Value::Number(0.0), operand)
            }
            Expr::Not(operand) => not(self.expr(operand, params, out)),
            Expr::Binary(op @ (BinaryOp::And | BinaryOp::Or), left, right)
                if self.calls(&**right) != Calls::None =>
            {
                self.short_circuit(*op == BinaryOp::And, left, right, params, out)
            }
            Expr::Binary(op, left, right) => {
                let left = self.expr(left, params, out);
                let mut right = self.expr(right, params, out);
                if matches!(op, BinaryOp::Divide | BinaryOp::Modulo) {
                    right = self.checked_divisor(right);
                }
                binary(*op, left, right)
            }
            Expr::Join(left, right) => {
                let left = self.expr(left, params, out);
                let right = self.expr(right, params, out);
                operator(Operator::Join, left, right)
            }
            Expr::Item(list, index) => {
                let index = self.checked_index(Check::Item, index, &[*list], params, out);
                Value::Item(self.variable(*list), Box::new(position(index)))
            }
            Expr::Length(list) => Value::Length(self.variable(*list)),
            Expr::Cell(ends, row, column) => {
                let row = self.expr(row, params, out);
                let column = self.expr(column, params, out);
                let (row, column) = self.checked_cell(*ends, row, column);
                self.cell(*ends, row, column)
            }
            Expr::RowLength(ends, row) => {
                let row = self.expr(row, params, out);
                let row = self.checked_row(*ends, row);
                let row = self.reusable(row);
                let is_row = operator(Operator::Less, row.clone(), Value::Length(self.variable(*ends)));
                let (start, end) = self.row(*ends, row);
                operator(Operator::Multiply, operator(Operator::Subtract, end, start), is_row)
            }
            Expr::After(statements, value) => {
                self.before(statements, params, out);
                let value = self.expr(value, params, out);
                self.read_now(value, out)
            }
            Expr::Choose(condition, yes, no) => {
                let sides = [Piece::One(yes), Piece::One(no)];
                self.chosen(condition, sides, 1, params, out).swap_remove(0)
            }
            Expr::Contains(lists, value, search) => {
                let mut values = self.operand(value, params, out);
                match search {
                    Search::Scratch => {
                        Value::Contains(self.variable(lists[0]), Box::new(values.swap_remove(0)))
                    }
                    Search::Exact => {
                        let position = self.search_exactly(lists, values);
                        operator(Operator::Greater, position, Value::Number(0.0))
                    }
                }
            }
            Expr::IndexOf(lists, value, search) => {
                let mut values = self.operand(value, params, out);
                let position = match search {
                    Search::Scratch => {
                        Value::Position(self.variable(lists[0]), Box::new(values.swap_remove(0)))
                    }
                    Search::Exact => self.search_exactly(lists, values),
                };
                operator(Operator::Subtract, position, Value::Number(1.0))
            }
            Expr::SameText(left, right) => {
                let left = self.expr(left, params, out);
                let right = self.expr(right, params, out);
                self.same_text(left, right)
            }
            Expr::SameStruct(left, right, types) => {
                // Each side is only worked out once, and gives a value for each part.
                let left = self.struct_values(left, false, params, out);
                let right = self.struct_values(right, false, params, out);
                let parts = left.into_iter().zip(right).zip(types);
                let parts = parts.map(|((left, right), ty)| match ty {
                    Type::Str => self.same_text(left, right),
                    _ => same_value(left, right, *ty),
                });
                all(parts.collect())
            }
            Expr::StructText(value, texts) => {
                let values = self.struct_values(value, false, params, out);
                let mut texts = texts.iter().cloned().map(Value::Text);
                let mut parts: Vec<Value> = texts.next().into_iter().collect();
                for (value, text) in values.into_iter().zip(texts) {
                    parts.extend([value, text]);
                }
                tree(Operator::Join, parts)
            }
            Expr::PlaceInAlphabet(letter) => {
                let letter = self.expr(letter, params, out);
                Value::Position(letters::lists().letters, Box::new(letter))
            }
            Expr::Letter(case, place) => {
                let lists = letters::lists();
                let list = if *case == Case::Upper { lists.capitals } else { lists.letters };
                Value::Item(list, Box::new(self.expr(place, params, out)))
            }
            Expr::IsNum(operand) => {
                let value = self.expr(operand, params, out);
                let value = self.reusable(value);
                // Adding 0 turns text that is not a number into 0, which is then not equal to the text.
                let number = operator(Operator::Add, Value::Number(0.0), value.clone());
                operator(Operator::Equal, number, value)
            }
        }
    }

    /// Keeps a value that something else in the same statement could change.
    fn read_now(&mut self, value: Value, out: &mut Vec<Block>) -> Value {
        self.release_for(std::slice::from_ref(&value), out);
        let temporary = self.temporary();
        out.push(Block::Set(temporary.clone(), value));
        Value::Variable(temporary)
    }

    /// How many items there are before a row of a list of lists, and up to its end. `ends` has the second for each row.
    fn row(&self, ends: VarId, row: Value) -> (Value, Value) {
        let ends = self.variable(ends);
        // Scratch counts from 1, so this finds the row before it. For the first one, that is empty, and counts as 0.
        let start = match fold::number(&row) {
            Some(0.0) => Value::Number(0.0),
            _ => Value::Item(ends.clone(), Box::new(row.clone())),
        };
        (start, Value::Item(ends, Box::new(position(row))))
    }

    /// The index of an item of a row among the items of all rows, or -1 if the row has no such item.
    fn cell(&mut self, ends: VarId, row: Value, column: Value) -> Value {
        let row = self.reusable(row);
        let column = self.reusable(column);
        let (start, end) = self.row(ends, row);
        let length = match fold::number(&start) {
            Some(0.0) => end,
            _ => operator(Operator::Subtract, end, start.clone()),
        };
        let is_before_end = operator(Operator::Less, column.clone(), length);
        let is_item = match fold::number(&column) {
            Some(number) if number >= 0.0 => is_before_end,
            _ => {
                let is_before_start = operator(Operator::Less, column.clone(), Value::Number(0.0));
                operator(Operator::And, not(is_before_start), is_before_end)
            }
        };
        let place = match fold::number(&start) {
            Some(0.0) => position(column),
            _ => operator(Operator::Add, start, position(column)),
        };
        // Scratch counts `true` as 1 and `false` as 0. No list has an item at position 0.
        let position = operator(Operator::Multiply, place, is_item);
        operator(Operator::Subtract, position, Value::Number(1.0))
    }

    /// Where to find an item in all the lists that hold a part of it. `changes` is for a statement that changes them.
    fn shared_position(&mut self, index: Value, lists: &[VarRef], changes: bool) -> Value {
        // As in `i + 1`, which is not worth a variable.
        const SMALL: usize = 3;
        let position = position(index);
        if lists.len() == 1 {
            return position;
        }
        let mut reads = BTreeSet::new();
        collect_reads(&position, &mut reads);
        // A reporter such as `random` can differ each time it runs, but this is one item. A list that has changed can
        // give another position too.
        let can_differ =
            contains_hook(&position, &|_| true) || changes && lists.iter().any(|list| reads.contains(list));
        if can_differ || size(&position).1 > SMALL { self.reusable(position) } else { position }
    }

    /// What a call to a function returns, without a custom block.
    fn inlined(&mut self, function: &sema::Function, args: Vec<Value>, out: &mut Vec<Block>) -> Vec<Value> {
        let FunctionBody::Block { statements, .. } = &function.body else {
            unreachable!("bindings are never custom blocks")
        };
        let [Stmt::Return(Some(value))] = &statements[..] else {
            unreachable!("only functions like this have a size")
        };
        let args = args.into_iter().enumerate();
        // Working out an argument again takes time, and could give something else.
        let args = args.map(|(index, arg)| match uses(value, index) {
            0 | 1 => arg,
            _ => self.reusable(arg),
        });
        let args = Params::Filled(args.collect());
        self.operand(value, &args, out)
    }

    /// For a value that is used twice. Anything that takes blocks to work out is kept in a variable.
    fn reusable(&mut self, value: Value) -> Value {
        if is_simple(&value) {
            return value;
        }
        let temporary = self.temporary();
        self.delayed.push((temporary.clone(), vec![Block::Set(temporary.clone(), value)]));
        Value::Variable(temporary)
    }

    /// `left && right` if `is_and`, else `left || right`, where `right` has calls that may have to be skipped.
    fn short_circuit(
        &mut self,
        is_and: bool,
        left: &Expr,
        right: &Expr,
        params: &Params,
        out: &mut Vec<Block>,
    ) -> Value {
        // Like a comparison or search on its own, one on the right reads variables after the calls of the statement.
        let is_delayed = self.calls(right) == Calls::Pure;
        let left = self.expr(left, params, out);
        if !is_delayed {
            self.release_for(std::slice::from_ref(&left), out);
        }
        let result = self.temporary();
        let mut blocks = vec![Block::Set(result.clone(), left)];
        if !is_delayed {
            out.append(&mut blocks);
        }

        // Copies made on the right stay inside the `if`. Ones from before it may also be needed after it, so they
        // cannot be made there.
        let earlier = std::mem::take(&mut self.delayed);
        let mut body = Vec::new();
        let right = self.last_expr(right, params, &mut body);
        body.push(Block::Set(result.clone(), right));
        self.delayed = earlier;
        let value = Value::Variable(result.clone());
        let undecided = if is_and { value.clone() } else { not(value.clone()) };
        if is_delayed {
            blocks.push(Block::If(undecided, body, Vec::new()));
            self.delayed.push((result, blocks));
        } else {
            let mut reads = BTreeSet::new();
            collect_used(&body, &mut reads);
            self.release_read(reads, out);
            out.push(Block::If(undecided, body, Vec::new()));
        }
        value
    }

    /// One of these values, in variables that only exist for this statement.
    fn chosen(
        &mut self,
        condition: &Expr,
        sides: [Piece; 2],
        count: usize,
        params: &Params,
        out: &mut Vec<Block>,
    ) -> Vec<Value> {
        let targets: Vec<VarRef> = (0..count).map(|_| self.temporary()).collect();
        self.choose(condition, sides, &targets, params, out);
        targets.into_iter().map(Value::Variable).collect()
    }

    /// Sets these to the first value if the condition holds, or else to the second one.
    fn choose(
        &mut self,
        condition: &Expr,
        sides: [Piece; 2],
        targets: &[VarRef],
        params: &Params,
        out: &mut Vec<Block>,
    ) {
        let condition = self.expr(condition, params, out);
        self.release_for(std::slice::from_ref(&condition), out);
        let mut used = BTreeSet::new();
        let [yes, no] = sides.map(|side| {
            // As in `short_circuit`, copies made in here stay inside the `if`.
            let earlier = std::mem::take(&mut self.delayed);
            let mut body = Vec::new();
            if let Some((condition, sides)) = choice(side) {
                self.choose(condition, sides, targets, params, &mut body);
            } else {
                let values = match side {
                    Piece::One(value) => vec![self.last_expr(value, params, &mut body)],
                    Piece::Struct(value) => {
                        let values = self.struct_values(value, true, params, &mut body);
                        self.release_all(&mut body);
                        values
                    }
                    Piece::Call(_) | Piece::Lists(_) => unreachable!("these are not values"),
                };
                self.write_together(targets, values, &mut body, Block::Set);
            }
            self.delayed = earlier;
            collect_used(&body, &mut used);
            body
        });
        self.release_read(used, out);
        out.push(Block::If(condition, yes, no));
    }

    /// How many single values a struct has.
    fn width(&self, value: &StructValue) -> usize {
        match value {
            StructValue::Variables(ids) | StructValue::Item(ids, _) => ids.len(),
            StructValue::Params(range) | StructValue::Part(_, range) => range.len(),
            StructValue::New(fields, _) => {
                let widths = fields.iter().map(|field| match field {
                    Operand::One(_) => 1,
                    Operand::Struct(value) => self.width(value),
                });
                widths.sum()
            }
            StructValue::Call(call) => self.script.functions[call.function.0].results,
            StructValue::After(_, value) | StructValue::Choose(_, value, _) => self.width(value),
        }
    }

    /// The block for a call to a `[stdcall]` function.
    fn binding(&mut self, hook: &Hook, mut args: Vec<Value>, call: Span, out: &mut Vec<Block>) -> HookBlock {
        let nothing = HookBlock { opcode: String::new(), inputs: Vec::new() };
        if self.too_large.is_some() {
            return nothing;
        }
        let has_calls = self.calls_in(slot_values(hook)) != Calls::None;
        for (index, arg) in args.iter_mut().enumerate() {
            if slot_values(hook).map(|value| uses(value, index)).sum::<usize>() < 2 {
                continue;
            }
            // A reporter such as `random` can differ each time it runs, and a call between two uses can change a
            // variable, but a parameter has one value.
            let mut reads = BTreeSet::new();
            collect_reads(arg, &mut reads);
            // What a function returns would also be copied, which can add up.
            let is_inlined = self.inlines && !is_simple(arg);
            if is_inlined || contains_hook(arg, &|_| true) || (has_calls && !reads.is_empty()) {
                let temporary = self.temporary();
                let value = std::mem::replace(arg, Value::Variable(temporary.clone()));
                self.delayed.push((temporary.clone(), vec![Block::Set(temporary, value)]));
            }
        }
        if self.binding_nesting < MAX_BINDING_NESTING {
            self.binding_nesting += 1;
            let hook = self.hook(hook, &Params::Filled(args), out);
            self.binding_nesting -= 1;
            let (depth, blocks) = hook_size(&hook);
            if self.too_large.is_none() && depth <= MAX_EXPR_DEPTH && blocks <= MAX_BINDING_BLOCKS {
                return hook;
            }
        }
        // Each enclosing binding replaces this, which leaves the call that is not inside a binding.
        let message = "the [stdcall] functions used here expand to too many blocks".into();
        self.too_large = Some((Diagnostic { span: call, message }, self.function));
        nothing
    }

    /// Whether the functions that a statement calls for its values can all be copied into it. Then nothing can run
    /// between what would have been a call and the statement, so it does not matter that they read variables later.
    fn can_inline(&self, statement: &Stmt) -> bool {
        let values: Vec<Piece> = match statement {
            Stmt::Set(_, value, _) | Stmt::Add(_, value) | Stmt::Return(Some(value)) => vec![value.into()],
            Stmt::Change(_, value, _)
            | Stmt::Remove(_, value)
            | Stmt::If(value, ..)
            | Stmt::Repeat(value, _)
            | Stmt::WaitUntil(value) => vec![value.into()],
            Stmt::Call(call) if !call.before.is_empty() => return false,
            Stmt::Insert(_, index, value) | Stmt::Replace(_, index, value) => {
                vec![index.into(), value.into()]
            }
            Stmt::Update(_, index, _, value) => vec![index.into(), value.into()],
            Stmt::Fill(_, items) => items.iter().map(Piece::from).collect(),
            Stmt::Store(stored) => {
                let values = stored.iter().flat_map(|stored| match &stored.value {
                    Source::Value(value) => std::slice::from_ref(value),
                    Source::Items(items) => items,
                    Source::List(_) => &[],
                });
                values.map(Piece::from).collect()
            }
            Stmt::Call(call) => match &self.script.functions[call.function.0].body {
                FunctionBody::Binding(hook) if checks_again(hook) => return false,
                FunctionBody::Binding(hook) => {
                    slot_values(hook).chain(call.args.iter().map(Piece::from)).collect()
                }
                // The call itself comes after its arguments.
                FunctionBody::Block { .. } => call.args.iter().map(Piece::from).collect(),
            },
            Stmt::Hook(hook) if checks_again(hook) => return false,
            Stmt::Hook(hook) => slot_values(hook).collect(),
            // The parts of these are statements of their own, or have no values.
            Stmt::Print(line) => vec![line.into()],
            Stmt::Fail(Some(text), _) => vec![text.into()],
            Stmt::While(..)
            | Stmt::For { .. }
            | Stmt::Fail(None, _)
            | Stmt::At(_)
            | Stmt::Show(..)
            | Stmt::Send { .. }
            | Stmt::Return(None)
            | Stmt::Break
            | Stmt::Continue => {
                return false;
            }
        };
        self.can_inline_all(&values)
    }

    fn can_inline_all(&self, values: &[Piece]) -> bool {
        self.calls_in(values.iter().copied()) != Calls::None
            && self.inlined_size(values.iter().copied()).is_some()
    }

    /// The size of a call to a function, without its arguments. Can only use functions that come before it.
    fn function_size(&self, function: &sema::Function) -> Option<(usize, usize)> {
        match &function.body {
            FunctionBody::Binding(hook) => self.hook_size(hook),
            FunctionBody::Block { statements, .. } => match &statements[..] {
                [Stmt::Return(Some(value))] => {
                    self.inlined_size([value.into()]).filter(|(_, blocks)| *blocks <= MAX_INLINE_BLOCKS)
                }
                _ => None,
            },
        }
    }

    /// The height and number of blocks that these turn into, at most, counted as in `size`. Nothing if they need a
    /// custom block, or are too large without one.
    fn inlined_size<'e>(&self, pieces: impl IntoIterator<Item = Piece<'e>>) -> Option<(usize, usize)> {
        let mut total = (0, 0);
        for piece in pieces {
            if self.has_check(piece) {
                return None;
            }
            // What this adds to the height and number of blocks of the ones inside it.
            let (depth, blocks) = match piece {
                Piece::Struct(StructValue::Variables(variables)) => (1, variables.len()),
                Piece::Struct(StructValue::Params(range)) => (1, range.len()),
                // The position can be worked out again for each part if it is small.
                Piece::Struct(StructValue::Item(lists, _)) => (2, 4 * lists.len()),
                Piece::Struct(StructValue::New(..) | StructValue::Part(..)) => (0, 0),
                Piece::Struct(StructValue::Call(call)) if call.before.is_empty() => {
                    (*self.sizes.get(call.function.0)?)?
                }
                Piece::One(expr) => self.own_size(expr)?,
                Piece::Struct(StructValue::Call(_) | StructValue::After(..) | StructValue::Choose(..))
                | Piece::Call(_)
                | Piece::Lists(_) => return None,
            };
            // The slots of a hook are already in its size.
            let is_hook = matches!(piece, Piece::One(Expr::Hook(_)));
            let inside = if is_hook { (0, 0) } else { self.inlined_size(piece.inside())? };
            let (depth, blocks) = (depth + inside.0, blocks + inside.1);
            total = (total.0.max(depth), total.1 + blocks);
        }
        // Leaves room for the block of the statement, which has the same limits if it is a binding.
        (total.0 < MAX_EXPR_DEPTH && total.1 < MAX_BINDING_BLOCKS).then_some(total)
    }

    /// The height and number of blocks that an expression adds to the ones inside it. For a hook, with those.
    fn own_size(&self, expr: &Expr) -> Option<(usize, usize)> {
        Some(match expr {
            Expr::Number(_) | Expr::Text(_) | Expr::Variable(_) | Expr::Param(_) | Expr::Length(_) => (1, 1),
            Expr::Bool(_) => (2, 3),
            Expr::SameText(left, right) if sema::needs_letters(left, right) => return None,
            // Also two letters and the blocks to join them.
            Expr::SameText(..) => (2, 5),
            Expr::SameStruct(_, _, types) if types.contains(&Type::Str) => return None,
            // An `and` and a comparison for each part. The `and` blocks are a tree, which 100 parts make 7 high.
            Expr::SameStruct(_, _, types) => (9, 2 * types.len()),
            // The texts around the values and the blocks to join them, which are a tree too.
            Expr::StructText(_, texts) => (9, 3 * texts.len()),
            Expr::Contains(_, _, Search::Exact) | Expr::IndexOf(_, _, Search::Exact) => return None,
            // The arguments go into the function.
            Expr::Call(call) if call.before.is_empty() => (*self.sizes.get(call.function.0)?)?,
            Expr::Call(_) | Expr::After(..) | Expr::Choose(..) => return None,
            Expr::Cell(..) => (7, 18),
            Expr::RowLength(..) => (3, 8),
            Expr::Hook(hook) => self.hook_size(hook)?,
            Expr::Not(_) | Expr::Contains(..) | Expr::PlaceInAlphabet(_) | Expr::Letter(..) => (1, 1),
            Expr::Negate(_) => (1, 2),
            Expr::Item(..) | Expr::IndexOf(..) => (2, 3),
            Expr::IsNum(_) => (2, 5),
            Expr::Binary(BinaryOp::NotEqual | BinaryOp::GreaterEqual | BinaryOp::LessEqual, ..) => (2, 2),
            Expr::Binary(..) | Expr::Join(..) => (1, 1),
            Expr::Part(..) => (0, 0),
        })
    }

    /// Like `inlined_size`, for a block that is a value.
    fn hook_size(&self, hook: &Hook) -> Option<(usize, usize)> {
        if blocks::pauses(&hook.opcode) {
            return None;
        }
        let (depth, blocks) = self.inlined_size(slot_values(hook))?;
        Some((depth + 1, blocks + 1))
    }

    /// Which custom blocks working out a value runs.
    fn calls<'e>(&self, value: impl Into<Piece<'e>>) -> Calls {
        let value = value.into();
        if self.inlines {
            return Calls::None;
        }
        let own = match value {
            _ if self.has_check(value) => Calls::Pure,
            Piece::One(Expr::Contains(_, _, Search::Exact) | Expr::IndexOf(_, _, Search::Exact)) => {
                Calls::Pure
            }
            Piece::One(Expr::SameText(left, right)) if sema::needs_letters(left, right) => Calls::Pure,
            Piece::One(Expr::SameStruct(_, _, types)) if types.contains(&Type::Str) => Calls::Pure,
            Piece::One(Expr::Call(call)) | Piece::Struct(StructValue::Call(call)) => {
                self.calls[call.function.0]
            }
            Piece::One(Expr::After(..)) | Piece::Struct(StructValue::After(..)) | Piece::Call(_) => {
                Calls::Functions
            }
            // It takes blocks of its own as well.
            Piece::One(Expr::Choose(..)) | Piece::Struct(StructValue::Choose(..)) => Calls::Functions,
            _ => Calls::None,
        };
        own.max(self.calls_in(value.inside()))
    }

    fn calls_in<'e>(&self, values: impl IntoIterator<Item = Piece<'e>>) -> Calls {
        values.into_iter().map(|value| self.calls(value)).max().unwrap_or(Calls::None)
    }

    fn hook(&mut self, hook: &Hook, params: &Params, out: &mut Vec<Block>) -> HookBlock {
        let inputs = hook
            .slots
            .iter()
            .map(|slot| {
                let value = self.expr(&slot.value, params, out);
                let input = match &slot.kind {
                    SlotKind::Input(ty) => HookInput::Value(*ty, value),
                    SlotKind::Color => HookInput::Color(value),
                    SlotKind::Field(_) => HookInput::Field(value),
                    SlotKind::Message => HookInput::Message(value),
                    SlotKind::Menu(opcode, choices) => {
                        let shown = blocks::default_choice(opcode).map(str::to_owned);
                        let shown = shown.or_else(|| choices.first().cloned()).unwrap_or_default();
                        // If the number is a text, Scratch looks for something with that name first.
                        let has_names = blocks::NAME_MENUS.contains(&opcode.as_str());
                        let value = if slot.is_number && has_names { fold::as_number(value) } else { value };
                        HookInput::Menu { opcode: opcode.clone(), shown, value, is_number: slot.is_number }
                    }
                };
                (slot.key.clone(), input)
            })
            .collect();
        HookBlock { opcode: hook.opcode.clone(), inputs }
    }

    fn temporary(&mut self) -> VarRef {
        let temporary = self.own_variable(&format!("temp {}", self.next_temporary + 1));
        self.next_temporary += 1;
        temporary
    }

    /// A variable of the compiler that belongs to the current function or script.
    fn own_variable(&mut self, purpose: &str) -> VarRef {
        // Each function and script has its own, so that nothing can overwrite what another is still using.
        let (owner, label) = match self.function {
            Some(id) => (Owner::Function(id.0, self.copies.copy(id.0, self.event)), self.function_label(id)),
            None => (Owner::Event(self.event), self.copies.owner(self.event).into()),
        };
        let variable = self.names.compiler(purpose, owner, &label, false);
        self.temporaries.insert(variable.clone());
        variable
    }

    /// The function's name, with its signature if it is overloaded, and with the script that the copy is for.
    fn function_label(&self, id: FunctionId) -> String {
        let function = &self.script.functions[id.0];
        let overloaded = self.script.functions[..id.0].iter().any(|other| {
            let is_block = matches!(other.body, FunctionBody::Block { .. });
            // Versions for other places have that in their name.
            let is_same = !function.instance.is_empty() && other.signature == function.signature;
            other.name == function.name && !is_same && (other.is_own() || other.used && is_block)
        });
        let name = if overloaded { function.signature.clone() } else { function.name.clone() };
        name + &function.instance + &self.copies.suffix(id.0, self.copies.copy(id.0, self.event))
    }

    /// The variables that belong to the current copy of a function: its locals and its temporaries.
    fn owned_variables(&self, id: FunctionId) -> BTreeSet<VarRef> {
        let variables = self.script.variables.iter().enumerate();
        let locals = variables.filter(|(_, variable)| variable.scope == Scope::Function(id));
        let locals = locals.map(|(index, _)| self.variable(VarId(index)));
        locals.chain(self.temporaries.iter().cloned()).collect()
    }
}

/// A `for` loop that counts between numbers which are written out.
struct Counter {
    variable: VarRef,
    rounds: u32,
    /// Whether nothing outside the loop can use the variable.
    is_own: bool,
}

/// The condition and both sides of a value that chooses between two others.
fn choice(value: Piece<'_>) -> Option<(&Expr, [Piece<'_>; 2])> {
    match value {
        Piece::One(Expr::Choose(condition, yes, no)) => Some((condition, [Piece::One(yes), Piece::One(no)])),
        Piece::Struct(StructValue::Choose(condition, yes, no)) => {
            Some((condition, [Piece::Struct(yes), Piece::Struct(no)]))
        }
        _ => None,
    }
}

fn written_number(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(number) => Some(*number),
        Expr::Negate(operand) => written_number(operand).map(|number| -number),
        Expr::Binary(op, left, right) => {
            let op = match op {
                BinaryOp::Add => Operator::Add,
                BinaryOp::Subtract => Operator::Subtract,
                BinaryOp::Multiply => Operator::Multiply,
                BinaryOp::Divide => Operator::Divide,
                BinaryOp::Modulo => Operator::Modulo,
                _ => return None,
            };
            fold::arithmetic(op, written_number(left)?, written_number(right)?)
        }
        _ => None,
    }
}

/// How often a loop runs that goes on while `first`, plus `step` for each round, is less than `last`, or whatever `op`
/// says. Nothing if it would not end, or if adding up `step` could need rounding.
fn rounds(first: f64, op: BinaryOp, last: f64, step: f64) -> Option<u32> {
    const LARGEST: f64 = 1e9;
    let is_exact = |number: f64| number.fract() == 0.0 && number.abs() <= LARGEST;
    // Whole numbers are less than 2.5 if they are less than 3, and at most 2.5 if they are at most 2.
    let (last, includes_last) = match op {
        BinaryOp::Less => (last.ceil(), false),
        BinaryOp::LessEqual => (last.floor(), true),
        BinaryOp::Greater => (last.floor(), false),
        BinaryOp::GreaterEqual => (last.ceil(), true),
        _ => return None,
    };
    if ![first, last, step].into_iter().all(is_exact) {
        return None;
    }
    let goes_up = matches!(op, BinaryOp::Less | BinaryOp::LessEqual);
    let (distance, step) = if goes_up { (last - first, step) } else { (first - last, -step) };
    let distance = distance as i64 + i64::from(includes_last);
    if distance <= 0 {
        return Some(0);
    }
    if step <= 0.0 {
        return None;
    }
    let step = step as i64;
    u32::try_from((distance + step - 1) / step).ok()
}

/// Whether any of these blocks set the variable.
fn changes(blocks: &[Block], variable: &VarRef) -> bool {
    blocks.iter().any(|block| match block {
        Block::Set(other, _) | Block::Change(other, _) | Block::Restore(_, other) => other == variable,
        Block::Call { uses, .. } => {
            uses.given.contains(variable) || uses.passed.iter().any(|passed| passed.own == *variable)
        }
        Block::If(_, body, otherwise) => changes(body, variable) || changes(otherwise, variable),
        Block::RepeatUntil(_, body) | Block::Repeat(_, body) => changes(body, variable),
        _ => false,
    })
}

/// Whether a value takes no blocks to work out.
fn is_simple(value: &Value) -> bool {
    matches!(
        value,
        Value::Number(_) | Value::Computed(_) | Value::Text(_) | Value::Variable(_) | Value::Param(_)
    )
}

fn slot_values(hook: &Hook) -> impl Iterator<Item = Piece<'_>> {
    hook.slots.iter().map(|slot| Piece::One(&slot.value))
}

/// Whether a block could work out its values again while it waits. A call in them only runs once.
fn checks_again(hook: &Hook) -> bool {
    blocks::needs_refresh(&hook.opcode) || blocks::is_unchecked(&hook.opcode)
}

/// Where Scratch finds the item with this index. Its lists start at 1.
fn position(index: Value) -> Value {
    let is_one = |value: &Value| fold::number(value) == Some(1.0);
    match index {
        Value::Number(number) => Value::Number(number + 1.0),
        // The value before it is a number already, unless a raw block says otherwise.
        Value::Operator(Operator::Subtract, left, right)
            if is_one(&right) && !matches!(*left, Value::Hook(_)) =>
        {
            *left
        }
        other => operator(Operator::Add, other, Value::Number(1.0)),
    }
}

/// Scratch has no blocks for `!=`, `>=` and `<=`, only for their opposites.
fn binary(op: BinaryOp, left: Value, right: Value) -> Value {
    let (op, negated) = match op {
        BinaryOp::Add => (Operator::Add, false),
        BinaryOp::Subtract => (Operator::Subtract, false),
        BinaryOp::Multiply => (Operator::Multiply, false),
        BinaryOp::Divide => (Operator::Divide, false),
        BinaryOp::Modulo => (Operator::Modulo, false),
        BinaryOp::And => (Operator::And, false),
        BinaryOp::Or => (Operator::Or, false),
        BinaryOp::Equal => (Operator::Equal, false),
        BinaryOp::Greater => (Operator::Greater, false),
        BinaryOp::Less => (Operator::Less, false),
        BinaryOp::NotEqual => (Operator::Equal, true),
        BinaryOp::GreaterEqual => (Operator::Less, true),
        BinaryOp::LessEqual => (Operator::Greater, true),
    };
    let value = operator(op, left, right);
    if negated { not(value) } else { value }
}

/// A block of Scratch that gives a value.
fn reporter(opcode: &str, inputs: Vec<(&str, HookInput)>) -> Value {
    let inputs = inputs.into_iter().map(|(key, input)| (key.to_owned(), input)).collect();
    Value::Hook(HookBlock { opcode: opcode.into(), inputs })
}

/// Whether two values of the same type are equal, except that this ignores upper and lower case. See `same_text`.
fn same_value(left: Value, right: Value, ty: Type) -> Value {
    let may_be_number = |value: &Value| !matches!(value, Value::Text(text) if !sema::looks_like_number(text));
    if ty != Type::Str || !may_be_number(&left) || !may_be_number(&right) {
        return operator(Operator::Equal, left, right);
    }
    let never_number = |value| match value {
        Value::Text(text) => Value::Text(format!("{TEXT_LETTER}{text}")),
        other => operator(Operator::Join, Value::Text(TEXT_LETTER.into()), other),
    };
    operator(Operator::Equal, never_number(left), never_number(right))
}

/// What all of these paths start with, such as `enemies.pos` for `enemies.pos.x` and `enemies.pos.y`. Leaves at least
/// the last name of each.
fn shared_path<'a>(paths: &[&'a str]) -> &'a str {
    let mut shared = paths[0];
    while let Some((shorter, _)) = shared.rsplit_once('.') {
        shared = shorter;
        if paths.iter().all(|path| path.strip_prefix(shared).is_some_and(|rest| rest.starts_with('.'))) {
            break;
        }
    }
    shared
}

/// Whether all of these conditions hold. There is at least one.
fn all(conditions: Vec<Value>) -> Value {
    tree(Operator::And, conditions)
}

/// Puts the operator between all of these values. There is at least one.
fn tree(op: Operator, mut values: Vec<Value>) -> Value {
    if values.len() == 1 {
        return values.remove(0);
    }
    // Halves keep the blocks from getting very deep.
    let right = values.split_off(values.len().div_ceil(2));
    operator(op, tree(op, values), tree(op, right))
}

/// How often a value refers to a parameter.
fn uses<'e>(value: impl Into<Piece<'e>>, param: usize) -> usize {
    match value.into() {
        Piece::One(Expr::Param(index)) => usize::from(*index == param),
        Piece::Struct(StructValue::Params(range)) => usize::from(range.contains(&param)),
        other => other.inside().into_iter().map(|value| uses(value, param)).sum(),
    }
}

/// The height of the tree of blocks, and how many there are.
pub fn size(value: &Value) -> (usize, usize) {
    let (depth, blocks) = match value {
        Value::Number(_)
        | Value::Computed(_)
        | Value::Text(_)
        | Value::Variable(_)
        | Value::Param(_)
        | Value::Length(_) => (0, 0),
        Value::Not(value) | Value::Item(_, value) | Value::Contains(_, value) | Value::Position(_, value) => {
            size(value)
        }
        Value::Operator(_, left, right) => {
            let (left, right) = (size(left), size(right));
            (left.0.max(right.0), left.1 + right.1)
        }
        Value::Hook(hook) => return hook_size(hook),
    };
    (depth + 1, blocks + 1)
}

pub fn hook_size(hook: &HookBlock) -> (usize, usize) {
    let mut total = (0, 0);
    for (_, input) in &hook.inputs {
        let value = input.value();
        let (depth, blocks) = size(value);
        total = (total.0.max(depth), total.1 + blocks);
    }
    (total.0 + 1, total.1 + 1)
}

/// Whether a value has a block of the script in it that `test` is true for.
fn contains_hook(value: &Value, test: &impl Fn(&HookBlock) -> bool) -> bool {
    match value {
        Value::Hook(hook) => {
            test(hook) || hook.inputs.iter().any(|(_, input)| contains_hook(input.value(), test))
        }
        Value::Number(_)
        | Value::Computed(_)
        | Value::Text(_)
        | Value::Variable(_)
        | Value::Param(_)
        | Value::Length(_) => false,
        Value::Not(value) | Value::Item(_, value) | Value::Contains(_, value) | Value::Position(_, value) => {
            contains_hook(value, test)
        }
        Value::Operator(_, left, right) => contains_hook(left, test) || contains_hook(right, test),
    }
}

/// Adds every variable a value reads to `reads`.
pub fn collect_reads(value: &Value, reads: &mut BTreeSet<VarRef>) {
    match value {
        Value::Number(_) | Value::Computed(_) | Value::Text(_) | Value::Param(_) => {}
        Value::Variable(variable) | Value::Length(variable) => {
            reads.insert(variable.clone());
        }
        Value::Item(list, value) | Value::Contains(list, value) | Value::Position(list, value) => {
            reads.insert(list.clone());
            collect_reads(value, reads);
        }
        Value::Not(operand) => collect_reads(operand, reads),
        Value::Operator(_, left, right) => {
            collect_reads(left, reads);
            collect_reads(right, reads);
        }
        Value::Hook(hook) => collect_hook_reads(hook, reads),
    }
}

fn collect_hook_reads(hook: &HookBlock, reads: &mut BTreeSet<VarRef>) {
    for (_, input) in &hook.inputs {
        let value = input.value();
        collect_reads(value, reads);
    }
}

/// Whether any of these blocks do something other than work with values.
fn runs_scratch_blocks(blocks: &[Block]) -> bool {
    blocks.iter().any(|block| match block {
        Block::Hook(_) => true,
        Block::If(_, body, otherwise) => runs_scratch_blocks(body) || runs_scratch_blocks(otherwise),
        Block::RepeatUntil(_, body) | Block::Repeat(_, body) => runs_scratch_blocks(body),
        _ => false,
    })
}

/// Whether nothing can run after this block, in which case Scratch has no way to attach anything below it.
fn ends_script(block: Option<&Block>) -> bool {
    match block {
        Some(Block::Stop | Block::Jump(_)) => true,
        Some(Block::Hook(hook)) => stops_script(hook),
        // Becomes a "forever" block.
        Some(Block::RepeatUntil(condition, _)) => fold::known_bool(condition) == Some(false),
        _ => false,
    }
}

/// Whether the end of these blocks is never reached.
fn never_finishes(blocks: &[Block]) -> bool {
    match blocks.last() {
        Some(Block::If(_, body, otherwise)) => never_finishes(body) && never_finishes(otherwise),
        last => ends_script(last),
    }
}

/// Whether any of these blocks can jump. Loops inside them have already replaced their own jumps.
fn has_jump(jump: Jump, blocks: &[Block]) -> bool {
    blocks.iter().any(|block| match block {
        Block::Jump(other) => *other == jump,
        Block::If(_, body, otherwise) => has_jump(jump, body) || has_jump(jump, otherwise),
        _ => false,
    })
}

fn jump_name(jump: Jump) -> Value {
    Value::Text(if jump == Jump::Break { "break" } else { "continue" }.into())
}

fn has_jumped(jump: Jump, state: &VarRef) -> Value {
    operator(Operator::Equal, Value::Variable(state.clone()), jump_name(jump))
}

/// Moves the blocks that come after a jump to where they do not run after it. After an `if` that always jumps, that
/// is its other half. If it only jumps sometimes, they go in an `if` that checks `has_jumped`, and `is_checked` is set.
fn skip_after(jump: Jump, mut blocks: Vec<Block>, has_jumped: &Value, is_checked: &mut bool) -> Vec<Block> {
    let Some(first) = blocks.iter().position(|block| has_jump(jump, std::slice::from_ref(block))) else {
        return blocks;
    };
    let mut rest = blocks.split_off(first + 1);
    let Some(Block::If(condition, mut body, mut otherwise)) = blocks.pop() else {
        // The jump itself, so the rest never runs.
        blocks.push(Block::Jump(jump));
        return blocks;
    };
    match (never_finishes(&body), never_finishes(&otherwise)) {
        (true, true) => rest.clear(),
        (true, false) => otherwise.append(&mut rest),
        (false, true) => body.append(&mut rest),
        (false, false) => {}
    }
    let body = skip_after(jump, body, has_jumped, is_checked);
    let otherwise = skip_after(jump, otherwise, has_jumped, is_checked);
    blocks.push(Block::If(condition, body, otherwise));
    if !rest.is_empty() {
        *is_checked = true;
        let rest = skip_after(jump, rest, has_jumped, is_checked);
        blocks.push(Block::If(not(has_jumped.clone()), rest, Vec::new()));
    }
    blocks
}

/// Makes jumps set `state`, or leaves them out if nothing checks it.
fn replace_jumps(jump: Jump, blocks: Vec<Block>, state: Option<&VarRef>) -> Vec<Block> {
    let replaced = blocks.into_iter().filter_map(|block| match block {
        Block::Jump(other) if other == jump => state.map(|state| Block::Set(state.clone(), jump_name(jump))),
        Block::If(condition, body, otherwise) if has_jump(jump, &body) || has_jump(jump, &otherwise) => {
            let body = replace_jumps(jump, body, state);
            let otherwise = replace_jumps(jump, otherwise, state);
            Some(if body.is_empty() && !otherwise.is_empty() {
                Block::If(not(condition), otherwise, body)
            } else {
                Block::If(condition, body, otherwise)
            })
        }
        other => Some(other),
    });
    replaced.collect()
}

/// Whether this is a "stop" block other than "stop other scripts".
pub fn stops_script(hook: &HookBlock) -> bool {
    let is_others =
        |input: &HookInput| matches!(input.value(), Value::Text(text) if text.starts_with("other "));
    hook.opcode == "control_stop" && !hook.inputs.iter().any(|(_, input)| is_others(input))
}

/// Nothing can be attached below "delete this clone" either, but it does nothing in a sprite that is not a clone, and
/// then the script goes on. An `if` around it has room for more below.
fn keep_going_after_caps(blocks: Vec<Block>) -> Vec<Block> {
    let count = blocks.len();
    let fixed = blocks.into_iter().enumerate().map(|(index, block)| match block {
        Block::Hook(hook) if hook.opcode == "control_delete_this_clone" && index + 1 < count => {
            Block::If(literal_bool(true), vec![Block::Hook(hook)], Vec::new())
        }
        Block::If(condition, body, otherwise) => {
            Block::If(condition, keep_going_after_caps(body), keep_going_after_caps(otherwise))
        }
        Block::RepeatUntil(condition, body) => Block::RepeatUntil(condition, keep_going_after_caps(body)),
        Block::Repeat(rounds, body) => Block::Repeat(rounds, keep_going_after_caps(body)),
        other => other,
    });
    fixed.collect()
}

/// Adds every variable the blocks read or set to `used`.
fn collect_used(blocks: &[Block], used: &mut BTreeSet<VarRef>) {
    for block in blocks {
        match block {
            Block::Set(variable, value) | Block::Change(variable, value) => {
                used.insert(variable.clone());
                collect_reads(value, used);
            }
            Block::If(condition, body, otherwise) => {
                collect_reads(condition, used);
                collect_used(body, used);
                collect_used(otherwise, used);
            }
            Block::RepeatUntil(value, body) | Block::Repeat(value, body) => {
                collect_reads(value, used);
                collect_used(body, used);
            }
            Block::Call { args, uses, .. } => {
                used.extend(uses.given.iter().chain(uses.passed.iter().map(|passed| &passed.own)).cloned());
                args.iter().for_each(|arg| collect_reads(arg, used));
            }
            Block::Hook(hook) => collect_hook_reads(hook, used),
            Block::Append(_, value) | Block::Remove(_, value) => collect_reads(value, used),
            Block::Insert(_, position, value) | Block::Replace(_, position, value) => {
                collect_reads(position, used);
                collect_reads(value, used);
            }
            Block::Restore(_, variable) => {
                used.insert(variable.clone());
            }
            Block::Stop | Block::Jump(_) | Block::RemoveLast(_) | Block::Clear(_) | Block::Show(..) => {}
        }
    }
}

/// Adds every variable and list that the blocks show on the stage to `shown`.
fn collect_shown(blocks: &[Block], shown: &mut BTreeSet<VarRef>) {
    for block in blocks {
        match block {
            Block::Show(variable, true) => {
                shown.insert(variable.clone());
            }
            Block::If(_, body, otherwise) => {
                collect_shown(body, shown);
                collect_shown(otherwise, shown);
            }
            Block::RepeatUntil(_, body) | Block::Repeat(_, body) => collect_shown(body, shown),
            _ => {}
        }
    }
}

/// Scratch variables are shared by every running copy of a custom block. A function that calls itself therefore
/// saves the variables it still needs before the call, and restores them afterwards.
struct Recursion<'a> {
    /// The custom blocks that can lead to the current one.
    proccodes: BTreeSet<&'a str>,
    owned: BTreeSet<VarRef>,
    /// The owned ones that the function was given, so that whatever called it still needs them.
    passed: BTreeSet<VarRef>,
    /// The list to save them in.
    stack: &'a VarRef,
}

/// Variables whose values are still needed.
pub type Live = BTreeSet<VarRef>;

/// The label of the custom block that saves a list, or that restores it.
fn saver(list: &VarRef, restores: bool) -> String {
    format!("{} {}", if restores { "restore" } else { "save" }, list.name)
}

/// The custom blocks that put the items of a list on the list with saved values, and that take them off again.
fn savers(list: &VarRef, stack: &VarRef) -> [Procedure; 2] {
    let last = || Value::Length(stack.clone());
    let end = || Value::Item(stack.clone(), Box::new(last()));
    // Goes backwards through the list. The number of items left to do is on top of the ones that are done.
    let number = || Value::Number(1.0);
    let round = vec![
        Block::Insert(stack.clone(), last(), Value::Item(list.clone(), Box::new(end()))),
        Block::Replace(stack.clone(), last(), operator(Operator::Subtract, end(), number())),
    ];
    let save = vec![
        Block::Append(stack.clone(), Value::Length(list.clone())),
        Block::Repeat(Value::Length(list.clone()), round),
        Block::Replace(stack.clone(), last(), Value::Length(list.clone())),
    ];
    // The number of items goes to the front of the list while it fills up.
    let count = || Value::Item(list.clone(), Box::new(number()));
    let restore = vec![
        Block::Clear(list.clone()),
        Block::Append(list.clone(), end()),
        Block::RemoveLast(stack.clone()),
        Block::Repeat(count(), vec![Block::Append(list.clone(), end()), Block::RemoveLast(stack.clone())]),
        Block::Remove(list.clone(), number()),
    ];
    let procedure =
        |body, restores| Procedure { proccode: saver(list, restores), params: Vec::new(), body, warp: true };
    [procedure(save, false), procedure(restore, true)]
}

impl Recursion<'_> {
    /// Adds the saving and restoring. `live` is what is still needed after `blocks`. Adds what is saved to `all_saved`.
    fn protect(&self, blocks: &mut Vec<Block>, mut live: Live, all_saved: &mut Vec<VarRef>) {
        for mut block in std::mem::take(blocks).into_iter().rev() {
            // Built back to front, and reversed at the end.
            match &mut block {
                Block::Call { proccode, uses, .. }
                    if !uses.passed.is_empty() || self.proccodes.contains(proccode.as_str()) =>
                {
                    live.extend(self.passed.iter().cloned());
                    let passed = std::mem::take(&mut uses.passed);
                    let mut saved = Vec::new();
                    if self.proccodes.contains(proccode.as_str()) {
                        saved.extend(live.intersection(&self.owned).cloned());
                        // What the call changes stays like that.
                        saved.retain(|variable| {
                            passed.iter().all(|passed| passed.own != *variable)
                                && (!uses.given.contains(variable)
                                    || passed.iter().any(|passed| passed.other == *variable))
                        });
                    }
                    all_saved.extend(saved.iter().cloned());
                    let call = |list: &VarRef, restores| {
                        let (proccode, uses) = (saver(list, restores), Uses::default());
                        Block::Call { proccode, args: Vec::new(), uses }
                    };
                    for variable in &saved {
                        if variable.is_list {
                            blocks.push(call(variable, true));
                        } else {
                            blocks.push(Block::RemoveLast(self.stack.clone()));
                            blocks.push(Block::Restore(self.stack.clone(), variable.clone()));
                        }
                    }
                    // Copying them back is only needed if anything reads them.
                    let mut before = Vec::new();
                    for Passed { own, before: copy, after, .. } in passed {
                        if live.contains(&own) {
                            blocks.push(after);
                        }
                        live.insert(own);
                        before.push(copy);
                    }
                    live = needed_before(&block, live);
                    blocks.push(block);
                    blocks.append(&mut before);
                    blocks.extend(saved.into_iter().rev().map(|variable| match variable.is_list {
                        true => call(&variable, false),
                        false => Block::Append(self.stack.clone(), Value::Variable(variable)),
                    }));
                    continue;
                }
                Block::If(_, body, otherwise) => {
                    self.protect(body, live.clone(), all_saved);
                    self.protect(otherwise, live.clone(), all_saved);
                }
                Block::RepeatUntil(..) | Block::Repeat(..) => {
                    let mut at_check = needed_before(&block, live.clone());
                    if let Block::Repeat(_, body) = &block {
                        // The number of rounds is not worked out again.
                        at_check = live.clone();
                        at_check.append(&mut needed_before_all(body, Live::new()));
                    }
                    if let Block::RepeatUntil(_, body) | Block::Repeat(_, body) = &mut block {
                        self.protect(body, at_check, all_saved);
                    }
                }
                _ => {}
            }
            live = needed_before(&block, live);
            blocks.push(block);
        }
        blocks.reverse();
    }
}

pub fn needed_before_all(blocks: &[Block], live: Live) -> Live {
    blocks.iter().rev().fold(live, |live, block| needed_before(block, live))
}

/// What is needed before `block`, given what is needed after it.
pub fn needed_before(block: &Block, mut live: Live) -> Live {
    match block {
        Block::Set(variable, value) => {
            live.remove(variable);
            collect_reads(value, &mut live);
        }
        Block::Change(variable, value) => {
            live.insert(variable.clone());
            collect_reads(value, &mut live);
        }
        Block::Call { args, uses, .. } => {
            uses.filled.iter().for_each(|list| {
                live.remove(list);
            });
            live.extend(uses.given.iter().chain(uses.passed.iter().map(|passed| &passed.own)).cloned());
            args.iter().for_each(|arg| collect_reads(arg, &mut live));
        }
        Block::Hook(hook) => collect_hook_reads(hook, &mut live),
        Block::If(condition, body, otherwise) => {
            let mut either = needed_before_all(body, live.clone());
            live = needed_before_all(otherwise, live);
            live.append(&mut either);
            collect_reads(condition, &mut live);
        }
        Block::RepeatUntil(condition, body) => {
            // Whatever the body reads before writing is needed from one round to the next.
            live.append(&mut needed_before_all(body, Live::new()));
            collect_reads(condition, &mut live);
        }
        Block::Repeat(rounds, body) => {
            live.append(&mut needed_before_all(body, Live::new()));
            collect_reads(rounds, &mut live);
        }
        Block::Stop => live.clear(),
        Block::Jump(_) => unreachable!("loops replace their jumps"),
        Block::Append(_, value) | Block::Remove(_, value) => collect_reads(value, &mut live),
        Block::Insert(_, position, value) | Block::Replace(_, position, value) => {
            collect_reads(position, &mut live);
            collect_reads(value, &mut live);
        }
        Block::Restore(_, variable) => {
            live.remove(variable);
        }
        Block::Clear(list) => {
            live.remove(list);
        }
        Block::RemoveLast(_) | Block::Show(..) => {}
    }
    live
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares with counting the rounds one by one.
    #[test]
    fn rounds_are_counted_right() {
        let ends = [-7.0, -2.5, -1.0, 0.0, 0.5, 1.0, 2.0, 2.5, 6.0, 7.0];
        for op in [BinaryOp::Less, BinaryOp::LessEqual, BinaryOp::Greater, BinaryOp::GreaterEqual] {
            for first in -7..=7 {
                for step in -4..=4 {
                    for last in ends {
                        let mut value = f64::from(first);
                        let mut expected = 0;
                        while expected < 100
                            && match op {
                                BinaryOp::Less => value < last,
                                BinaryOp::LessEqual => value <= last,
                                BinaryOp::Greater => value > last,
                                _ => value >= last,
                            }
                        {
                            value += f64::from(step);
                            expected += 1;
                        }
                        let expected = (expected < 100).then_some(expected);
                        let found = rounds(f64::from(first), op, last, f64::from(step));
                        assert_eq!(found, expected, "{first} {op:?} {last}, step {step}");
                    }
                }
            }
        }
    }

    #[test]
    fn rounds_that_need_rounding_are_not_counted() {
        assert_eq!(rounds(0.0, BinaryOp::Less, 1.0, 0.1), None);
        assert_eq!(rounds(0.5, BinaryOp::Less, 3.0, 1.0), None);
        assert_eq!(rounds(0.0, BinaryOp::Less, 1e300, 1.0), None);
        assert_eq!(rounds(0.0, BinaryOp::Less, f64::INFINITY, 1.0), None);
        assert_eq!(rounds(0.0, BinaryOp::NotEqual, 3.0, 1.0), None);
    }
}

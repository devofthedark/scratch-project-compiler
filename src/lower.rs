//! Rewrites a checked script into things Scratch has blocks for.
//!
//! Scratch custom blocks cannot be used as values, so every call to one is moved in front of the statement that
//! needs it, and its result is kept in a temporary variable. A consequence is that calls run before the rest of
//! their statement, left to right. Everything else is read after them.
//!
//! The exception is a call on the right of `&&` or `||`. The left side is worked out first, and the call goes inside
//! an `if` block, so that it only runs if the left side does not decide the result.

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostics::{Diagnostic, Result, Span};
use crate::sema::{
    self, Call, Event, Expr, FunctionBody, FunctionId, Hook, Scope, Script, SlotKind, Stmt, Type, VarId,
};
use crate::syntax::ast::BinaryOp;
use crate::syntax::parser::MAX_EXPR_DEPTH;

/// Bindings are copied into each other, so a short script could ask for an enormous number of blocks.
const MAX_BINDING_BLOCKS: usize = 10_000;
const MAX_BINDING_NESTING: usize = 500;

/// A Scratch variable or list.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VarRef {
    pub name: String,
    pub id: String,
    /// Decides what it holds before it is set. Variables made by the compiler can hold anything, and count as `Num`.
    pub ty: Type,
}

#[derive(Debug)]
pub struct Program {
    pub is_stage: bool,
    /// Variables to create in this target.
    pub variables: Vec<VarRef>,
    /// What the top-level variables start from, by identifier.
    pub initial: BTreeMap<String, Literal>,
    /// These hold the variables of functions that are waiting for a call to themselves to finish.
    pub lists: Vec<VarRef>,
    pub procedures: Vec<Procedure>,
    pub scripts: Vec<EventScript>,
    /// Gives the top-level variables their first value again. Has to run before every `on` block.
    pub reset: Vec<Block>,
    /// The messages that the script sends and receives, and where.
    pub sent: Vec<(String, Span)>,
    pub received: Vec<(String, Span)>,
}

/// A value that is written out in the script.
#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    Text(String),
    Bool(bool),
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
    Call {
        proccode: String,
        args: Vec<Value>,
    },
    Hook(HookBlock),
    /// The second list runs if the condition is false.
    If(Value, Vec<Block>, Vec<Block>),
    RepeatUntil(Value, Vec<Block>),
    Stop,
    /// Adds the value of the second variable to the end of the list.
    Push(VarRef, VarRef),
    /// Copies the end of the list into the second variable, leaving it in place.
    Restore(VarRef, VarRef),
    RemoveLast(VarRef),
    ClearStack(VarRef),
}

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Text(String),
    Variable(VarRef),
    Param(String),
    Operator(Operator, Box<Value>, Box<Value>),
    Not(Box<Value>),
    Hook(HookBlock),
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
    /// The opcode of the menu, the option it shows under a value that is worked out, and the value.
    Menu(String, String, Value),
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
            | HookInput::Menu(_, _, value) => value,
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

/// What a sprite needs to know about the stage.
#[derive(Debug, Default)]
pub struct Stage {
    /// Variables that sprite scripts can use.
    pub shared: BTreeMap<String, Type>,
    /// Every variable the stage has in Scratch. The editor refuses a sprite variable with the same name.
    pub taken: BTreeSet<String>,
}

/// `target` is the sprite's name, or `.` for the stage.
pub fn lower(script: &Script, target: &str, stage: &Stage) -> Result<Program> {
    let copies = Copies::new(script);
    let mut names = Names { target, taken: stage.taken.clone(), created: Vec::new() };
    let variables = create_variables(script, &copies, &mut names);
    let mut lowerer = Lowerer {
        script,
        proccodes: proccodes(script, &copies),
        copies,
        variables,
        return_value: names.compiler("function_return_value", target),
        names,
        event: 0,
        function: None,
        next_temporary: 0,
        temporaries: BTreeSet::new(),
        delayed: Vec::new(),
        binding_nesting: 0,
        has_calls: Vec::new(),
        too_large: None,
    };
    for function in &script.functions {
        // Bindings can only use functions that come before them.
        let has_calls = match &function.body {
            FunctionBody::Block { .. } => true,
            FunctionBody::Binding(hook) => hook.slots.iter().any(|slot| lowerer.contains_call(&slot.value)),
        };
        lowerer.has_calls.push(has_calls);
    }
    let mut procedures = Vec::new();
    // The scripts that need a list for functions that call themselves.
    let mut stacks: BTreeMap<usize, VarRef> = BTreeMap::new();
    for (index, function) in script.functions.iter().enumerate() {
        let FunctionBody::Block { statements, calls_itself } = &function.body else { continue };
        if !function.used {
            continue;
        }
        for event in lowerer.copies.events[index].clone() {
            lowerer.event = event;
            lowerer.function = Some(FunctionId(index));
            lowerer.temporaries.clear();
            let mut body = lowerer.statements(statements, &Params::Own(function));
            let proccode = lowerer.proccodes[&(index, event)].clone();
            if *calls_itself {
                let owned = lowerer.owned_variables(FunctionId(index));
                let stack = lowerer.names.compiler("stack", &lowerer.copies.owner(target, event));
                let recursion = Recursion { proccode: &proccode, owned, stack: &stack };
                if recursion.protect(&mut body, BTreeSet::new()) {
                    stacks.insert(event, stack);
                }
            }
            procedures.push(Procedure {
                proccode,
                params: function.params.iter().map(|(name, _)| name.clone()).collect(),
                // Library functions that only work something out have nothing to show in between.
                warp: function.in_library && !runs_scratch_blocks(&body),
                body: keep_going_after_caps(body),
            });
        }
    }
    lowerer.function = None;
    let mut scripts = Vec::new();
    for (index, event) in script.events.iter().enumerate() {
        lowerer.event = index;
        let mut body = lowerer.statements(&event.body, &Params::Filled(Vec::new()));
        if let Some(stack) = stacks.get(&index) {
            // Stopping a script in the middle of a call leaves values behind.
            body.insert(0, Block::ClearStack(stack.clone()));
        }
        scripts.push(EventScript { event: event.event.clone(), body: keep_going_after_caps(body) });
    }
    if let Some(error) = lowerer.too_large {
        return Err(error);
    }
    let mut initial = BTreeMap::new();
    let mut reset = Vec::new();
    for (id, value) in &script.initial {
        let variable = lowerer.variable(*id);
        let literal = match value {
            Expr::Number(value) => Literal::Number(*value),
            Expr::Text(text) => Literal::Text(text.clone()),
            Expr::Bool(value) => Literal::Bool(*value),
            other => unreachable!("not written out: {other:?}"),
        };
        initial.insert(variable.id.clone(), literal);
        let value = lowerer.expr(value, &Params::Filled(Vec::new()), &mut Vec::new());
        reset.push(Block::Set(variable, value));
    }
    let lists: Vec<VarRef> = stacks.into_values().collect();
    let mut used = BTreeSet::new();
    procedures.iter().for_each(|procedure| collect_used(&procedure.body, &mut used));
    scripts.iter().for_each(|script| collect_used(&script.body, &mut used));
    let mut variables = lowerer.names.created;
    variables.retain(|variable| !variable.name.starts_with(COMPILER_PREFIX) || used.contains(variable));
    Ok(Program {
        is_stage: target == ".",
        variables,
        initial,
        lists,
        procedures,
        scripts,
        reset,
        sent: script.sent.clone(),
        received: script.received.clone(),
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
            if !function.pauses {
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

    /// Who the compiler's own variables of a script belong to.
    fn owner(&self, target: &str, event: usize) -> String {
        if event == 0 { target.into() } else { format!("{target}_on {}", self.labels[event]) }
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
        let reference = match variable.scope {
            Scope::Stage => {
                VarRef { name: variable.name.clone(), id: variable_id(".", &variable.name), ty: variable.ty }
            }
            Scope::TopLevel => names.create(&variable.name, "script", variable.ty),
            _ => continue,
        };
        created.insert((id, 0), reference);
    }
    for (id, variable) in variables() {
        if let Scope::Event(event) = variable.scope {
            let owner = &copies.labels[event];
            created.insert((id, 0), names.create(&variable.name, owner, variable.ty));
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
            let owner = format!("{}{}", function.name, copies.suffix(index, *event));
            // The script did not choose the names in the library, so it should not lose them either.
            let qualified = format!("{owner}.{}", variable.name);
            let name = if function.in_library { &qualified } else { &variable.name };
            created.insert((id, *event), names.create(name, &owner, variable.ty));
        }
    }
    created
}

const COMPILER_PREFIX: &str = "__scratch_compiler_";

/// Hands out variable names that are unique within the target and the stage.
struct Names<'a> {
    target: &'a str,
    taken: BTreeSet<String>,
    created: Vec<VarRef>,
}

impl Names<'_> {
    /// Uses `name` if it is free, else `owner.name`, else adds a number. Source names never contain a dot.
    fn create(&mut self, name: &str, owner: &str, ty: Type) -> VarRef {
        let mut unique = name.to_owned();
        let mut attempt = 1;
        while self.taken.contains(&unique) {
            unique =
                if attempt == 1 { format!("{owner}.{name}") } else { format!("{owner}.{name}.{attempt}") };
            attempt += 1;
        }
        self.insert(unique, ty)
    }

    /// A variable the source has no name for. The same purpose and owner always give the same variable.
    fn compiler(&mut self, purpose: &str, owner: &str) -> VarRef {
        let name = format!("{COMPILER_PREFIX}{purpose}_{owner}");
        match self.created.iter().find(|variable| variable.name == name) {
            Some(variable) => variable.clone(),
            None => self.insert(name, Type::Num),
        }
    }

    fn insert(&mut self, name: String, ty: Type) -> VarRef {
        self.taken.insert(name.clone());
        let variable = VarRef { id: variable_id(self.target, &name), name, ty };
        self.created.push(variable.clone());
        variable
    }
}

/// Predictable, so that sprites can refer to the stage's variables. The prefix keeps the variables of different
/// sprites apart, and keeps Scratch from confusing names such as `toString` with its own.
fn variable_id(target: &str, name: &str) -> String {
    format!("{target}:{name}")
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
            let rest = format!("{}{}", copies.suffix(index, *event), " %s".repeat(function.params.len()));
            let mut proccode = format!("{}{rest}", function.name);
            if taken.contains(&proccode) {
                proccode = format!("{}{rest}", function.signature());
            }
            taken.insert(proccode.clone());
            result.insert((index, *event), proccode);
        }
    }
    result
}

/// What parameters stand for.
enum Params<'a> {
    /// The arguments of the custom block being defined.
    Own(&'a sema::Function),
    /// The values passed to a binding.
    Filled(Vec<Value>),
}

struct Lowerer<'a> {
    script: &'a Script,
    copies: Copies,
    proccodes: BTreeMap<(usize, usize), String>,
    variables: BTreeMap<(VarId, usize), VarRef>,
    return_value: VarRef,
    names: Names<'a>,
    /// The script that the current code is for, by position.
    event: usize,
    function: Option<FunctionId>,
    next_temporary: usize,
    /// The ones that the current function uses.
    temporaries: BTreeSet<VarRef>,
    /// Copies of binding arguments, held back so that they are read after the calls of the statement.
    delayed: Vec<(VarRef, Value)>,
    binding_nesting: usize,
    /// Whether a call to each function runs a custom block.
    has_calls: Vec<bool>,
    /// Set when bindings expand to too many blocks. The result is then thrown away.
    too_large: Option<Diagnostic>,
}

impl Lowerer<'_> {
    fn variable(&self, id: VarId) -> VarRef {
        let copy = match self.script.variables[id.0].scope {
            Scope::Function(function) => self.copies.copy(function.0, self.event),
            _ => 0,
        };
        self.variables[&(id, copy)].clone()
    }

    fn call(&self, function: FunctionId, args: Vec<Value>) -> Block {
        let copy = self.copies.copy(function.0, self.event);
        Block::Call { proccode: self.proccodes[&(function.0, copy)].clone(), args }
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
        match statement {
            Stmt::Set(variable, value) => {
                let value = self.last_expr(value, params, out);
                out.push(Block::Set(self.variable(*variable), value));
            }
            Stmt::Call(call) => {
                let args = self.exprs(&call.args, params, out);
                match &self.script.functions[call.function.0].body {
                    FunctionBody::Binding(hook) => {
                        let hook = self.binding(hook, args, call.span, out);
                        self.release_all(out);
                        out.push(Block::Hook(hook));
                    }
                    FunctionBody::Block { .. } => {
                        self.release_all(out);
                        out.push(self.call(call.function, args));
                    }
                }
            }
            Stmt::Hook(hook) => {
                let hook = self.hook(hook, params, out);
                self.release_all(out);
                out.push(Block::Hook(hook));
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    let value = self.last_expr(value, params, out);
                    out.push(Block::Set(self.return_value.clone(), value));
                }
                out.push(Block::Stop);
            }
            Stmt::If(condition, body, otherwise) => {
                let condition = self.last_expr(condition, params, out);
                let body = self.statements(body, params);
                let otherwise = self.statements(otherwise, params);
                out.push(Block::If(condition, body, otherwise));
            }
            Stmt::While(condition, body) => {
                let mut calls = Vec::new();
                let condition = self.last_expr(condition, params, &mut calls);
                let mut body = self.statements(body, params);
                if !ends_script(body.last()) {
                    // The calls in the condition have to run again before each check.
                    body.extend(calls.iter().cloned());
                }
                out.append(&mut calls);
                out.push(Block::RepeatUntil(not(condition), body));
            }
        }
    }

    /// Like `expr`, for the last value a statement needs before its own block.
    fn last_expr(&mut self, expr: &Expr, params: &Params, out: &mut Vec<Block>) -> Value {
        let value = self.expr(expr, params, out);
        self.release_all(out);
        value
    }

    fn release_all(&mut self, out: &mut Vec<Block>) {
        out.extend(self.delayed.drain(..).map(|(variable, value)| Block::Set(variable, value)));
    }

    /// Adds the held back copies that a call with these arguments needs.
    fn release_for(&mut self, args: &[Value], out: &mut Vec<Block>) {
        let mut reads = BTreeSet::new();
        args.iter().for_each(|arg| collect_reads(arg, &mut reads));
        self.release_read(reads, out);
    }

    /// Adds the held back copies that are among `reads`, and the ones those need.
    fn release_read(&mut self, mut reads: BTreeSet<VarRef>, out: &mut Vec<Block>) {
        // A copy can only use the ones before it.
        for (variable, value) in self.delayed.iter().rev() {
            if reads.contains(variable) {
                collect_reads(value, &mut reads);
            }
        }
        for (variable, value) in std::mem::take(&mut self.delayed) {
            if reads.contains(&variable) {
                out.push(Block::Set(variable, value));
            } else {
                self.delayed.push((variable, value));
            }
        }
    }

    fn exprs(&mut self, exprs: &[Expr], params: &Params, out: &mut Vec<Block>) -> Vec<Value> {
        exprs.iter().map(|expr| self.expr(expr, params, out)).collect()
    }

    /// Returns the value of `expr`, after adding any calls it needs to `out`.
    fn expr(&mut self, expr: &Expr, params: &Params, out: &mut Vec<Block>) -> Value {
        match expr {
            Expr::Number(value) => Value::Number(*value),
            Expr::Text(text) => Value::Text(text.clone()),
            Expr::Bool(value) => literal_bool(*value),
            Expr::Variable(variable) => Value::Variable(self.variable(*variable)),
            Expr::Param(index) => match params {
                Params::Own(function) => Value::Param(function.params[*index].0.clone()),
                Params::Filled(values) => values[*index].clone(),
            },
            Expr::Call(call) => {
                let args = self.exprs(&call.args, params, out);
                match &self.script.functions[call.function.0].body {
                    FunctionBody::Binding(hook) => Value::Hook(self.binding(hook, args, call.span, out)),
                    FunctionBody::Block { .. } => {
                        self.release_for(&args, out);
                        out.push(self.call(call.function, args));
                        let temporary = self.temporary();
                        out.push(Block::Set(temporary.clone(), Value::Variable(self.return_value.clone())));
                        Value::Variable(temporary)
                    }
                }
            }
            Expr::Hook(hook) => Value::Hook(self.hook(hook, params, out)),
            Expr::Negate(operand) => {
                let operand = self.expr(operand, params, out);
                operator(Operator::Subtract, Value::Number(0.0), operand)
            }
            Expr::Not(operand) => not(self.expr(operand, params, out)),
            Expr::Binary(op @ (BinaryOp::And | BinaryOp::Or), left, right) if self.contains_call(right) => {
                self.short_circuit(*op == BinaryOp::And, left, right, params, out)
            }
            Expr::Binary(op, left, right) => {
                let left = self.expr(left, params, out);
                let right = self.expr(right, params, out);
                binary(*op, left, right)
            }
            Expr::Join(left, right) => {
                let left = self.expr(left, params, out);
                let right = self.expr(right, params, out);
                operator(Operator::Join, left, right)
            }
            Expr::Mismatch(left, right) => {
                // Only the calls matter.
                self.expr(left, params, out);
                self.expr(right, params, out);
                literal_bool(false)
            }
            Expr::IsNum(operand) => {
                let mut value = self.expr(operand, params, out);
                // The value is used twice, so anything that takes blocks to work out is kept in a variable.
                if matches!(value, Value::Operator(..) | Value::Not(_) | Value::Hook(_)) {
                    let temporary = self.temporary();
                    self.delayed.push((temporary.clone(), value));
                    value = Value::Variable(temporary);
                }
                // Adding 0 turns text that is not a number into 0, which is then not equal to the text.
                let number = operator(Operator::Add, Value::Number(0.0), value.clone());
                operator(Operator::Equal, number, value)
            }
        }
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
        let left = self.expr(left, params, out);
        self.release_for(std::slice::from_ref(&left), out);
        let result = self.temporary();
        out.push(Block::Set(result.clone(), left));

        // Copies made on the right stay inside the `if`. Ones from before it may also be needed after it, so they
        // cannot be made there.
        let earlier = std::mem::take(&mut self.delayed);
        let mut body = Vec::new();
        let right = self.last_expr(right, params, &mut body);
        body.push(Block::Set(result.clone(), right));
        self.delayed = earlier;
        let mut reads = BTreeSet::new();
        collect_used(&body, &mut reads);
        self.release_read(reads, out);

        let result = Value::Variable(result);
        let undecided = if is_and { result.clone() } else { not(result.clone()) };
        out.push(Block::If(undecided, body, Vec::new()));
        result
    }

    /// The block for a call to a `[stdcall]` function.
    fn binding(&mut self, hook: &Hook, mut args: Vec<Value>, call: Span, out: &mut Vec<Block>) -> HookBlock {
        let nothing = HookBlock { opcode: String::new(), inputs: Vec::new() };
        if self.too_large.is_some() {
            return nothing;
        }
        let has_calls = hook.slots.iter().any(|slot| self.contains_call(&slot.value));
        for (index, arg) in args.iter_mut().enumerate() {
            if hook.slots.iter().map(|slot| uses(&slot.value, index)).sum::<usize>() < 2 {
                continue;
            }
            // A reporter such as `random` can differ each time it runs, and a call between two uses can change a
            // variable, but a parameter has one value.
            let mut reads = BTreeSet::new();
            collect_reads(arg, &mut reads);
            if contains_hook(arg) || (has_calls && !reads.is_empty()) {
                let temporary = self.temporary();
                self.delayed.push((temporary.clone(), std::mem::replace(arg, Value::Variable(temporary))));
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
        self.too_large = Some(Diagnostic { span: call, message });
        nothing
    }

    /// Whether evaluating an expression runs a custom block.
    fn contains_call(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) | Expr::Variable(_) | Expr::Param(_) => false,
            Expr::Call(Call { function, args, .. }) => {
                self.has_calls[function.0] || args.iter().any(|arg| self.contains_call(arg))
            }
            Expr::Hook(hook) => hook.slots.iter().any(|slot| self.contains_call(&slot.value)),
            Expr::Negate(operand) | Expr::Not(operand) | Expr::IsNum(operand) => self.contains_call(operand),
            Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::Mismatch(left, right) => {
                self.contains_call(left) || self.contains_call(right)
            }
        }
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
                        let shown = choices.first().cloned().unwrap_or_default();
                        HookInput::Menu(opcode.clone(), shown, value)
                    }
                };
                (slot.key.clone(), input)
            })
            .collect();
        HookBlock { opcode: hook.opcode.clone(), inputs }
    }

    fn temporary(&mut self) -> VarRef {
        let target = self.names.target;
        // Each function and script has its own, so that nothing can overwrite what another is still using.
        let owner = match self.function {
            Some(id) => format!("{target}_{}", self.function_label(id)),
            None => self.copies.owner(target, self.event),
        };
        let temporary = self.names.compiler(&format!("tmp_var_{}", self.next_temporary), &owner);
        self.next_temporary += 1;
        self.temporaries.insert(temporary.clone());
        temporary
    }

    /// The function's name, with its signature if it is overloaded, and with the script that the copy is for.
    fn function_label(&self, id: FunctionId) -> String {
        let function = &self.script.functions[id.0];
        let overloaded = self.script.functions[..id.0].iter().any(|other| {
            let is_block = matches!(other.body, FunctionBody::Block { .. });
            other.name == function.name && (!other.in_library || other.used && is_block)
        });
        let name = if overloaded { function.signature() } else { function.name.clone() };
        name + &self.copies.suffix(id.0, self.copies.copy(id.0, self.event))
    }

    /// The variables that belong to the current copy of a function: its locals and its temporaries.
    fn owned_variables(&self, id: FunctionId) -> BTreeSet<VarRef> {
        let variables = self.script.variables.iter().enumerate();
        let locals = variables.filter(|(_, variable)| variable.scope == Scope::Function(id));
        let locals = locals.map(|(index, _)| self.variable(VarId(index)));
        locals.chain(self.temporaries.iter().cloned()).collect()
    }
}

fn operator(op: Operator, left: Value, right: Value) -> Value {
    Value::Operator(op, Box::new(left), Box::new(right))
}

/// Scratch has no block for `true` or `false`, and a variable set to the word would hold text instead.
fn literal_bool(value: bool) -> Value {
    operator(Operator::Equal, Value::Number(1.0), Value::Number(if value { 1.0 } else { 0.0 }))
}

fn not(value: Value) -> Value {
    match value {
        Value::Not(inner) => *inner,
        other => Value::Not(Box::new(other)),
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

/// How often an expression refers to a parameter.
fn uses(expr: &Expr, param: usize) -> usize {
    match expr {
        Expr::Param(index) => usize::from(*index == param),
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) | Expr::Variable(_) => 0,
        Expr::Call(call) => call.args.iter().map(|arg| uses(arg, param)).sum(),
        Expr::Hook(hook) => hook.slots.iter().map(|slot| uses(&slot.value, param)).sum(),
        Expr::Negate(operand) | Expr::Not(operand) | Expr::IsNum(operand) => uses(operand, param),
        Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::Mismatch(left, right) => {
            uses(left, param) + uses(right, param)
        }
    }
}

/// The height of the tree of blocks, and how many there are.
pub fn size(value: &Value) -> (usize, usize) {
    let (depth, blocks) = match value {
        Value::Number(_) | Value::Text(_) | Value::Variable(_) | Value::Param(_) => (0, 0),
        Value::Not(operand) => size(operand),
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

fn contains_hook(value: &Value) -> bool {
    match value {
        Value::Hook(_) => true,
        Value::Number(_) | Value::Text(_) | Value::Variable(_) | Value::Param(_) => false,
        Value::Not(operand) => contains_hook(operand),
        Value::Operator(_, left, right) => contains_hook(left) || contains_hook(right),
    }
}

/// Adds every variable a value reads to `reads`.
fn collect_reads(value: &Value, reads: &mut BTreeSet<VarRef>) {
    match value {
        Value::Number(_) | Value::Text(_) | Value::Param(_) => {}
        Value::Variable(variable) => {
            reads.insert(variable.clone());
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
        Block::RepeatUntil(_, body) => runs_scratch_blocks(body),
        _ => false,
    })
}

/// Whether nothing can run after this block, in which case Scratch has no way to attach anything below it.
fn ends_script(block: Option<&Block>) -> bool {
    match block {
        Some(Block::Stop) => true,
        Some(Block::Hook(hook)) => stops_script(hook),
        _ => false,
    }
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
        other => other,
    });
    fixed.collect()
}

/// Adds every variable the blocks read or set to `used`.
fn collect_used(blocks: &[Block], used: &mut BTreeSet<VarRef>) {
    for block in blocks {
        match block {
            Block::Set(variable, value) => {
                used.insert(variable.clone());
                collect_reads(value, used);
            }
            Block::If(condition, body, otherwise) => {
                collect_reads(condition, used);
                collect_used(body, used);
                collect_used(otherwise, used);
            }
            Block::RepeatUntil(condition, body) => {
                collect_reads(condition, used);
                collect_used(body, used);
            }
            Block::Call { args, .. } => args.iter().for_each(|arg| collect_reads(arg, used)),
            Block::Hook(hook) => collect_hook_reads(hook, used),
            Block::Push(_, variable) | Block::Restore(_, variable) => {
                used.insert(variable.clone());
            }
            Block::Stop | Block::RemoveLast(_) | Block::ClearStack(_) => {}
        }
    }
}

/// Scratch variables are shared by every running copy of a custom block. A function that calls itself therefore
/// saves the variables it still needs before the call, and restores them afterwards.
struct Recursion<'a> {
    proccode: &'a str,
    owned: BTreeSet<VarRef>,
    /// The list to save them in.
    stack: &'a VarRef,
}

type Live = BTreeSet<VarRef>;

impl Recursion<'_> {
    /// Adds the saving and restoring. `live` is what is still needed after `blocks`. Returns whether any was added.
    fn protect(&self, blocks: &mut Vec<Block>, mut live: Live) -> bool {
        let mut changed = false;
        for mut block in std::mem::take(blocks).into_iter().rev() {
            // Built back to front, and reversed at the end.
            match &mut block {
                Block::Call { proccode, .. } if proccode == self.proccode => {
                    let saved: Vec<VarRef> = live.intersection(&self.owned).cloned().collect();
                    changed |= !saved.is_empty();
                    live = Self::before(&block, live);
                    for variable in &saved {
                        blocks.push(Block::RemoveLast(self.stack.clone()));
                        blocks.push(Block::Restore(self.stack.clone(), variable.clone()));
                    }
                    blocks.push(block);
                    let push = |variable| Block::Push(self.stack.clone(), variable);
                    blocks.extend(saved.into_iter().rev().map(push));
                    continue;
                }
                Block::If(_, body, otherwise) => {
                    changed |= self.protect(body, live.clone());
                    changed |= self.protect(otherwise, live.clone());
                }
                Block::RepeatUntil(..) => {
                    let at_check = Self::before(&block, live.clone());
                    if let Block::RepeatUntil(_, body) = &mut block {
                        changed |= self.protect(body, at_check);
                    }
                }
                _ => {}
            }
            live = Self::before(&block, live);
            blocks.push(block);
        }
        blocks.reverse();
        changed
    }

    fn before_all(blocks: &[Block], live: Live) -> Live {
        blocks.iter().rev().fold(live, |live, block| Self::before(block, live))
    }

    /// What is needed before `block`, given what is needed after it.
    fn before(block: &Block, mut live: Live) -> Live {
        match block {
            Block::Set(variable, value) => {
                live.remove(variable);
                collect_reads(value, &mut live);
            }
            Block::Call { args, .. } => args.iter().for_each(|arg| collect_reads(arg, &mut live)),
            Block::Hook(hook) => collect_hook_reads(hook, &mut live),
            Block::If(condition, body, otherwise) => {
                let mut either = Self::before_all(body, live.clone());
                live = Self::before_all(otherwise, live);
                live.append(&mut either);
                collect_reads(condition, &mut live);
            }
            Block::RepeatUntil(condition, body) => {
                // Whatever the body reads before writing is needed from one round to the next.
                live.append(&mut Self::before_all(body, Live::new()));
                collect_reads(condition, &mut live);
            }
            Block::Stop => live.clear(),
            Block::Push(_, variable) => {
                live.insert(variable.clone());
            }
            Block::Restore(_, variable) => {
                live.remove(variable);
            }
            Block::RemoveLast(_) | Block::ClearStack(_) => {}
        }
        live
    }
}

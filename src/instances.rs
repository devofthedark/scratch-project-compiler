//! Gives functions that take lists a version of their own for each list.
//!
//! Scratch has no way to give a list to a custom block. The blocks of such a function therefore have to name the list,
//! and there is one custom block for each list that the script gives it. While a script is checked, the function works
//! with placeholders instead, which this replaces.

use std::collections::{BTreeMap, BTreeSet};

use crate::diagnostics::{Result, Span, fail};
use crate::sema::{
    Call, Expr, Function, FunctionBody, FunctionId, Hook, Operand, Scope, Script, Shared, Stmt, StructValue,
    VarId, Variable,
};

/// Functions that give their own lists to others can need twice as many versions at each step.
const MAX_INSTANCES: usize = 1000;

/// Returns the script without placeholders, or nothing if it has none.
pub fn fill_in(script: &Script) -> Result<Option<Script>> {
    if script.functions.iter().all(|function| function.lists.is_empty()) {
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
            && !script.functions[id.0].lists.is_empty()
        {
            variable.scope = Scope::Placeholder(id);
        }
    }
    for (index, function) in script.functions.iter().enumerate() {
        if function.lists.is_empty() {
            instances.instance(index, Vec::new(), function.span);
        }
    }
    let mut events = script.events.clone();
    for event in &mut events {
        event.calls = instances.fill(&mut event.body, BTreeMap::new(), None);
    }
    if let Some(span) = instances.too_many {
        return fail(
            span,
            format!("the lists that functions get here would need more than {MAX_INSTANCES} custom blocks"),
        );
    }
    let Instances { mut variables, functions, .. } = instances;
    let mut functions: Vec<(usize, usize, Function)> = functions
        .into_iter()
        .enumerate()
        .map(|(id, (original, function))| (original, id, function.expect("every one was finished")))
        .collect();
    // Functions only call ones that come before them, also with other lists.
    functions.sort_by_key(|(original, id, _)| (*original, *id));
    let places: BTreeMap<usize, usize> =
        functions.iter().enumerate().map(|(place, (_, id, _))| (*id, place)).collect();
    let mut functions: Vec<Function> = functions.into_iter().map(|(.., function)| function).collect();
    let mut order = Order(&places);
    for function in &mut functions {
        function.calls = function.calls.iter().map(|id| places[id]).collect();
        if let FunctionBody::Block { statements, .. } = &mut function.body {
            each_statement(statements, &mut order);
        }
    }
    for event in &mut events {
        event.calls = event.calls.iter().map(|id| places[id]).collect();
        each_statement(&mut event.body, &mut order);
    }
    for variable in &mut variables {
        if let Scope::Function(FunctionId(id)) = &mut variable.scope {
            *id = places[&*id];
        }
    }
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
    }))
}

struct Instances<'a> {
    script: &'a Script,
    variables: Vec<Variable>,
    /// Where each one is in the script, and what it is once it is finished.
    functions: Vec<(usize, Option<Function>)>,
    /// By place in the script and lists.
    known: BTreeMap<(usize, Vec<VarId>), usize>,
    /// Where the call is that needs too many.
    too_many: Option<Span>,
}

impl Instances<'_> {
    /// The version of a function for these lists. `call` is where the script needs it.
    fn instance(&mut self, original: usize, lists: Vec<VarId>, call: Span) -> usize {
        if let Some(id) = self.known.get(&(original, lists.clone())) {
            return *id;
        }
        let id = self.functions.len();
        // Known before its body is looked at, which can have a call to itself.
        self.known.insert((original, lists.clone()), id);
        let mut function = self.script.functions[original].clone();
        if id >= MAX_INSTANCES + self.script.functions.len() {
            self.too_many.get_or_insert(call);
            self.functions.push((original, Some(function)));
            return id;
        }
        self.functions.push((original, None));
        let is_only = function.lists.is_empty();
        let mut filled: BTreeMap<VarId, VarId> =
            function.lists.iter().copied().zip(lists.iter().copied()).collect();
        for (index, variable) in self.script.variables.iter().enumerate() {
            if variable.scope != Scope::Function(FunctionId(original)) {
                continue;
            }
            let own = Variable { scope: Scope::Function(FunctionId(id)), ..variable.clone() };
            if is_only {
                self.variables[index] = own;
            } else {
                filled.insert(VarId(index), VarId(self.variables.len()));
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
        function.lists = lists;
        self.functions[id].1 = Some(function);
        id
    }

    /// Replaces placeholders, and returns the functions that are called.
    fn fill(
        &mut self,
        statements: &mut [Stmt],
        filled: BTreeMap<VarId, VarId>,
        call: Option<Span>,
    ) -> BTreeSet<usize> {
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

/// Adds the lists to the names of functions with several versions, as in `weakest (enemies)`.
fn name(functions: &mut [Function], variables: &[Variable], script: &Script) {
    let mut count: BTreeMap<(usize, bool), usize> = BTreeMap::new();
    let key = |function: &Function| (function.span.start, function.from_stage);
    for function in functions.iter().filter(|function| function.used && !function.lists.is_empty()) {
        *count.entry(key(function)).or_default() += 1;
    }
    for function in functions {
        if count.get(&key(function)).is_none_or(|count| *count < 2) || function.lists.is_empty() {
            continue;
        }
        let same = |other: &&Function| other.span == function.span && other.from_stage == function.from_stage;
        let original = script.functions.iter().find(same).expect("it was made from this");
        let mut names: Vec<&str> = Vec::new();
        let mut last = None;
        for (placeholder, list) in original.lists.iter().zip(&function.lists) {
            let (placeholder, list) = (&script.variables[placeholder.0].name, &variables[list.0].name);
            let (param, path) = placeholder.split_at(placeholder.find('.').unwrap_or(placeholder.len()));
            // Once for each list, though one with structs is a Scratch list for each value.
            if last != Some(param) {
                names.push(list.strip_suffix(path).unwrap_or(list));
            }
            last = Some(param);
        }
        function.instance = format!(" ({})", names.join(", "));
    }
}

/// Something that goes through code and changes it.
trait Change {
    fn variable(&mut self, id: &mut VarId);
    fn call(&mut self, call: &mut Call);
}

struct Fill<'a, 'b> {
    instances: &'a mut Instances<'b>,
    /// What to use instead of a variable or list.
    filled: BTreeMap<VarId, VarId>,
    calls: BTreeSet<usize>,
    /// The call in the script that led here. If it is missing, this is the script itself.
    call: Option<Span>,
}

impl Change for Fill<'_, '_> {
    fn variable(&mut self, id: &mut VarId) {
        if let Some(filled) = self.filled.get(id) {
            *id = *filled;
        }
    }

    fn call(&mut self, call: &mut Call) {
        let span = self.call.unwrap_or(call.span);
        let id = self.instances.instance(call.function.0, call.lists.clone(), span);
        call.function = FunctionId(id);
        self.calls.insert(id);
    }
}

/// Changes functions to their new places.
struct Order<'a>(&'a BTreeMap<usize, usize>);

impl Change for Order<'_> {
    fn variable(&mut self, _: &mut VarId) {}

    fn call(&mut self, call: &mut Call) {
        call.function = FunctionId(self.0[&call.function.0]);
    }
}

fn each_statement(statements: &mut [Stmt], change: &mut impl Change) {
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
        Stmt::WaitUntil(condition) => in_expr(condition, change),
        Stmt::For { start, condition, step, body, .. } => {
            in_statement(start, change);
            in_expr(condition, change);
            in_statement(step, change);
            each_statement(body, change);
        }
    }
}

fn in_call(call: &mut Call, change: &mut impl Change) {
    call.args.iter_mut().for_each(|arg| in_operand(arg, change));
    call.lists.iter_mut().for_each(|list| change.variable(list));
    change.call(call);
}

fn each_in_hook(hook: &mut Hook, change: &mut impl Change) {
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
    }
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
    }
}

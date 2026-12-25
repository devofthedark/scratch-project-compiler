//! Calls with the names of parameters in front of values, such as `glide(1, y: 50, x: 0)`.
//!
//! Before anything else is checked, their values move to where they are without names. The names stay, so that the call
//! still only means a function that has them there.

use super::{Shared, SharedItem};
use crate::diagnostics::{Result, fail};
use crate::syntax::ast::{
    Call, Expr, ExprKind, File, ForEach, Function, Home, Item, Name, Param, Stmt, StmtKind,
};

/// What each parameter gets: the position of a value in the call, or nothing if it is left out.
type Order = Vec<Option<usize>>;

/// The same script, with the values of all calls in the order of the parameters.
pub(super) fn in_order(items: &[Item], library: &[Item], stage: Option<&Shared>) -> Result<Vec<Item>> {
    let function = |item: &'_ Item| match item {
        Item::Function(function) => Some(Callable::new(function, function.home)),
        _ => None,
    };
    let shared = stage.iter().flat_map(|stage| &stage.items).filter_map(|item| match item {
        SharedItem::Function(function) => Some(Callable::new(function, function.home.of_stage())),
        _ => None,
    });
    let (private, own) =
        items.iter().filter_map(function).partition(|function: &Callable| function.home.is_private);
    // Private functions hide the ones of other files. Functions of the script hide the ones of the stage, which hide the
    // ones of the library.
    let functions = [private, own, shared.collect(), library.iter().filter_map(function).collect()];
    let structs = items.iter().filter_map(|item| match item {
        Item::Struct(structure) => Some((structure.name.text.clone(), structure.home)),
        _ => None,
    });
    let from_stage = stage.iter().flat_map(|stage| &stage.structs);
    let from_stage = from_stage.map(|structure| (structure.name.clone(), structure.home.of_stage()));
    let mut functions =
        Functions { functions, structs: structs.chain(from_stage).collect(), file: File::default() };
    let mut items = items.to_vec();
    for item in &mut items {
        match item {
            Item::Struct(structure) => {
                functions.file = structure.home.file;
                let defaults = structure.fields.iter_mut().filter_map(|field| field.default.as_mut());
                defaults.into_iter().try_for_each(|value| functions.value(value))?;
            }
            Item::Enum(_) | Item::Import(_) => {}
            Item::Function(function) => {
                functions.file = function.home.file;
                let defaults = function.params.iter_mut().filter_map(|param| param.default.as_mut());
                defaults.into_iter().try_for_each(|value| functions.value(value))?;
                functions.block(&mut function.body)?;
            }
            Item::Event(event) => {
                functions.file = event.home.file;
                event.args.iter_mut().try_for_each(|value| functions.value(value))?;
                functions.block(&mut event.body)?;
            }
            Item::Statement(statement, home) => {
                functions.file = home.file;
                functions.statement(statement)?;
            }
        }
    }
    Ok(items)
}

/// What calls need to know about a function.
#[derive(Clone)]
struct Callable {
    name: String,
    params: Vec<Param>,
    home: Home,
}

impl Callable {
    fn new(function: &Function, home: Home) -> Self {
        Callable { name: function.name.text.clone(), params: function.params.clone(), home }
    }
}

struct Functions {
    /// All functions: the private ones of the script, its other ones, and those of the stage and of the library.
    functions: [Vec<Callable>; 4],
    /// The names of all structs, whose fields can have names in front of their values too.
    structs: Vec<(String, Home)>,
    /// The file with the code that this is about.
    file: File,
}

impl Functions {
    fn block(&self, statements: &mut [Stmt]) -> Result<()> {
        statements.iter_mut().try_for_each(|statement| self.statement(statement))
    }

    fn statement(&self, statement: &mut Stmt) -> Result<()> {
        match &mut statement.kind {
            StmtKind::Declare { value, .. } | StmtKind::Constant { value, .. } => self.value(value),
            StmtKind::Assign { place, value, .. } => {
                place.index.iter_mut().try_for_each(|index| self.value(index))?;
                place.column.iter_mut().try_for_each(|column| self.value(column))?;
                self.value(value)
            }
            StmtKind::Call(call) => self.call(call),
            StmtKind::Break(_) | StmtKind::Continue(_) => Ok(()),
            StmtKind::Labeled { body, .. } => self.statement(body),
            StmtKind::Return(value) => value.iter_mut().try_for_each(|value| self.value(value)),
            StmtKind::If { condition, body, otherwise } => {
                self.value(condition)?;
                self.block(body)?;
                self.block(otherwise)
            }
            StmtKind::While { condition, body } => {
                self.value(condition)?;
                self.block(body)
            }
            StmtKind::DoWhile { body, condition } => {
                self.block(body)?;
                self.value(condition)
            }
            StmtKind::For { start, condition, step, body } => {
                self.statement(start)?;
                self.value(condition)?;
                self.statement(step)?;
                self.block(body)
            }
            StmtKind::ForEach(ForEach { list, end, body, .. }) => {
                self.value(list)?;
                end.iter_mut().try_for_each(|end| self.value(end))?;
                self.block(body)
            }
            StmtKind::Repeat { count: value, body, .. } => {
                self.value(value)?;
                self.block(body)
            }
            StmtKind::Switch { value, cases, otherwise } => {
                self.value(value)?;
                for case in cases {
                    case.values.iter_mut().try_for_each(|value| self.value(value))?;
                    self.block(&mut case.body)?;
                }
                otherwise.iter_mut().try_for_each(|body| self.block(body))
            }
        }
    }

    fn value(&self, value: &mut Expr) -> Result<()> {
        match &mut value.kind {
            ExprKind::Number { .. }
            | ExprKind::Text(_)
            | ExprKind::Bool(_)
            | ExprKind::Variable(_)
            | ExprKind::Nothing => Ok(()),
            ExprKind::List(items) => items.iter_mut().try_for_each(|item| self.value(item)),
            ExprKind::Item { list: left, index: right } | ExprKind::Binary { left, right, .. } => {
                self.value(left)?;
                self.value(right)
            }
            ExprKind::Field { object: value, .. }
            | ExprKind::Negate(value)
            | ExprKind::Not(value)
            | ExprKind::Default(value, _) => self.value(value),
            ExprKind::Call(call) => self.call(call),
            ExprKind::Choose { condition, yes, no } => {
                self.value(condition)?;
                self.value(yes)?;
                self.value(no)
            }
            ExprKind::Switch { value, cases, otherwise } => {
                self.value(value)?;
                for case in cases {
                    case.values.iter_mut().try_for_each(|value| self.value(value))?;
                    self.value(&mut case.value)?;
                }
                otherwise.iter_mut().try_for_each(|value| self.value(value))
            }
        }
    }

    fn call(&self, call: &mut Call) -> Result<()> {
        call.args.iter_mut().try_for_each(|arg| self.value(arg))?;
        if call.labels.iter().all(Option::is_none) {
            return Ok(());
        }
        let named = |functions: &Vec<Callable>| -> Vec<Callable> {
            let named = functions.iter().filter(|other| other.name == call.name.text);
            named.filter(|other| other.home.is_for(self.file)).cloned().collect()
        };
        let groups = self.functions.each_ref().map(named);
        let is_struct =
            self.structs.iter().any(|(name, home)| *name == call.name.text && home.is_for(self.file));
        if is_struct && groups[0].is_empty() {
            return Ok(());
        }
        for functions in &groups {
            let mut found: Option<(Order, &Callable)> = None;
            for function in functions {
                let Some(order) = order(call, &function.params) else { continue };
                if found.as_ref().is_some_and(|(other, _)| *other != order) {
                    let message = format!(
                        "there are several functions `{0}` with these names, in different orders; write the values \
                         without names, so that it is clear which one is meant",
                        call.name.text
                    );
                    return fail(call.name.span, message);
                }
                found = found.or(Some((order, function)));
            }
            if let Some((order, function)) = found {
                arrange(call, order, &function.params, function.home.file);
                return Ok(());
            }
        }
        let functions: Vec<&Vec<Param>> = groups.iter().flatten().map(|function| &function.params).collect();
        if functions.is_empty() {
            // The error for that comes later.
            return Ok(());
        }
        why_not(call, &functions)
    }
}

/// What each parameter gets if a call can mean the function with these. Ends with the last one that has a value.
fn order(call: &Call, params: &[Param]) -> Option<Order> {
    let mut order: Order = vec![None; params.len()];
    for (position, label) in call.labels.iter().enumerate() {
        let param = match label {
            Some(label) => params.iter().position(|param| param.name.text == label.text)?,
            None if call.labels[..position].iter().any(Option::is_some) => return None,
            None => position,
        };
        if order.get(param)?.is_some() {
            return None;
        }
        order[param] = Some(position);
    }
    let is_there = |(value, param): (&Option<usize>, &Param)| value.is_some() || param.default.is_some();
    if !order.iter().zip(params).all(is_there) {
        return None;
    }
    let last = order.iter().rposition(Option::is_some)?;
    order.truncate(last + 1);
    Some(order)
}

/// `file` is the one with the function.
fn arrange(call: &mut Call, order: Order, params: &[Param], file: File) {
    let mut args: Vec<Option<Expr>> = std::mem::take(&mut call.args).into_iter().map(Some).collect();
    let labels = std::mem::take(&mut call.labels);
    for (value, param) in order.into_iter().zip(params) {
        let default = || {
            let default = param.default.clone().expect("only these can be left out");
            let (span, depth) = (call.name.span, default.depth);
            Expr { kind: ExprKind::Default(Box::new(default), file), span, depth }
        };
        call.args.push(
            value.map_or_else(default, |position| args[position].take().expect("it is only used once")),
        );
        call.labels.push(value.and_then(|position| labels[position].clone()));
    }
}

/// The error for a call that fits none of these.
fn why_not(call: &Call, functions: &[&Vec<Param>]) -> Result<()> {
    let name = &call.name.text;
    let first = call.labels.iter().position(Option::is_some).expect("it has one");
    if let Some(value) = call.labels[first..].iter().position(Option::is_none) {
        let message = "this value needs the name of its parameter too, because one before it has a name";
        return fail(call.args[first + value].span, message);
    }
    for (position, label) in call.labels.iter().enumerate() {
        let Some(label) = label else { continue };
        let has = |params: &&&Vec<Param>| params.iter().any(|param| param.name.text == label.text);
        let Some(params) = functions.iter().find(has) else {
            let message = format!(
                "`{name}` has no parameter `{}`; there is {}",
                label.text,
                signatures(name, functions)
            );
            return fail(label.span, message);
        };
        let is_same = |other: &Option<Name>| other.as_ref().is_some_and(|other| other.text == label.text);
        let in_front = params[..first.min(params.len())].iter().any(|param| param.name.text == label.text);
        if call.labels[..position].iter().any(is_same) || in_front && functions.len() == 1 {
            return fail(label.span, format!("`{}` already has a value", label.text));
        }
    }
    if let [params] = functions {
        let has_value = |(position, param): &(usize, &Param)| {
            *position < first || call.labels.iter().flatten().any(|label| label.text == param.name.text)
        };
        let missing = params.iter().enumerate().find(|param| !has_value(param) && param.1.default.is_none());
        if let Some((_, param)) = missing {
            let message = format!("`{name}` also needs a value for `{}`", param.name.text);
            return fail(call.name.span, message);
        }
    }
    fail(call.name.span, format!("no `{name}` takes these names; there is {}", signatures(name, functions)))
}

/// How calls write the names of these functions.
fn signatures(name: &str, functions: &[&Vec<Param>]) -> String {
    let mut signatures: Vec<String> = Vec::new();
    for params in functions {
        let params: Vec<String> = params.iter().map(|param| format!("{}: ...", param.name.text)).collect();
        let signature = format!("`{name}({})`", params.join(", "));
        // Some only differ in the types that they take.
        if !signatures.contains(&signature) {
            signatures.push(signature);
        }
    }
    signatures.join(" and ")
}

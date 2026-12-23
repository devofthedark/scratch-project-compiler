//! Checks names and types, and resolves every name to the thing it refers to.

use std::collections::BTreeSet;
use std::fmt;

use crate::diagnostics::{Result, Span, fail};
use crate::syntax::ast::{self, BinaryOp, ParamType, number_text};

const HOOK_VOID: &str = "__scratch_stdcall_hook_void";
const HOOK_RETURN: &str = "__scratch_stdcall_hook_return";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Num,
    Str,
    Bool,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Type::Num => "num",
            Type::Str => "str",
            Type::Bool => "bool",
        })
    }
}

impl From<ParamType> for Type {
    fn from(ty: ParamType) -> Self {
        match ty {
            ParamType::Num => Type::Num,
            ParamType::Str => Type::Str,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VarId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionId(pub usize);

/// Where a variable was declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Declared by the stage's script and shared with every sprite.
    Stage,
    TopLevel,
    Function(FunctionId),
}

#[derive(Debug)]
pub struct Variable {
    pub name: String,
    pub scope: Scope,
}

/// A checked script.
#[derive(Debug)]
pub struct Script {
    pub variables: Vec<Variable>,
    pub functions: Vec<Function>,
    pub main: Vec<Stmt>,
}

impl Script {
    /// The names other targets can see if this is the stage's script.
    pub fn top_level_names(&self) -> BTreeSet<String> {
        self.variables.iter().filter(|v| v.scope == Scope::TopLevel).map(|v| v.name.clone()).collect()
    }
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub returns_num: bool,
    pub body: FunctionBody,
}

impl Function {
    pub fn signature(&self) -> String {
        signature(&self.name, self.params.iter().map(|(_, ty)| *ty))
    }
}

#[derive(Debug)]
pub enum FunctionBody {
    /// Becomes a custom block.
    Block { statements: Vec<Stmt>, calls_itself: bool },
    /// A `[stdcall]` function: each call becomes this Scratch block, with the arguments filled in.
    Binding(Hook),
}

#[derive(Debug)]
pub struct Hook {
    pub opcode: String,
    pub slots: Vec<Slot>,
}

#[derive(Debug)]
pub struct Slot {
    pub key: String,
    pub kind: SlotKind,
    pub value: Expr,
}

#[derive(Debug)]
pub enum SlotKind {
    Input(Type),
    /// A menu built into the block.
    Field(BTreeSet<String>),
    /// A menu that is a block of its own, with this opcode.
    Menu(String, BTreeSet<String>),
}

#[derive(Debug)]
pub struct Call {
    pub function: FunctionId,
    pub args: Vec<Expr>,
    /// The name at the call.
    pub span: Span,
}

#[derive(Debug)]
pub enum Stmt {
    Set(VarId, Expr),
    Call(Call),
    Hook(Hook),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
}

#[derive(Debug)]
pub enum Expr {
    Number(f64),
    Text(String),
    Variable(VarId),
    Param(usize),
    Call(Call),
    Hook(Hook),
    Negate(Box<Expr>),
    Not(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
}

/// Checks one script. `stage` holds the variables shared by the stage; it is empty for the stage itself.
pub fn check(items: &[ast::Item], stage: &BTreeSet<String>) -> Result<Script> {
    let variables = stage.iter().map(|name| Variable { name: name.clone(), scope: Scope::Stage }).collect();
    let declared = items.iter().filter_map(|item| match item {
        ast::Item::Function(function) => Some(function.name.text.as_str()),
        ast::Item::Statement(_) => None,
    });
    let mut checker =
        Checker { variables, functions: Vec::new(), current: None, declared: declared.collect() };
    let mut main = Vec::new();
    for item in items {
        match item {
            ast::Item::Function(function) => checker.function(function)?,
            ast::Item::Statement(statement) => main.push(checker.statement(statement)?),
        }
    }
    Ok(Script { variables: checker.variables, functions: checker.functions, main })
}

struct Checker<'a> {
    variables: Vec<Variable>,
    functions: Vec<Function>,
    current: Option<Current>,
    /// Every function name in the script, including the ones that have not been checked yet.
    declared: BTreeSet<&'a str>,
}

/// The function being checked.
struct Current {
    id: FunctionId,
    name: String,
    params: Vec<(String, Type)>,
    returns_num: bool,
    is_binding: bool,
    calls_itself: bool,
}

/// What a call refers to.
enum Callee {
    Function(FunctionId),
    Hook(Hook),
}

impl Checker<'_> {
    fn function(&mut self, function: &ast::Function) -> Result<()> {
        let name = &function.name;
        check_reserved(name, &["__"])?;
        let mut params: Vec<(String, Type)> = Vec::new();
        for param in &function.params {
            // Scratch keeps arguments in a JavaScript object, which treats this name specially.
            if param.name.text == "__proto__" {
                return fail(param.name.span, "a parameter cannot be called `__proto__`");
            }
            if params.iter().any(|(other, _)| *other == param.name.text) {
                return fail(param.name.span, format!("parameter `{}` already exists", param.name.text));
            }
            params.push((param.name.text.clone(), param.ty.into()));
        }
        let id = FunctionId(self.functions.len());
        if self.find_function(&name.text, &params.iter().map(|(_, ty)| *ty).collect::<Vec<_>>()).is_some() {
            let signature = signature(&name.text, params.iter().map(|(_, ty)| *ty));
            return fail(name.span, format!("function `{signature}` already exists"));
        }

        self.current = Some(Current {
            id,
            name: name.text.clone(),
            params: params.clone(),
            returns_num: function.returns_num,
            is_binding: function.stdcall,
            calls_itself: false,
        });
        let body = if function.stdcall {
            FunctionBody::Binding(self.binding(function)?)
        } else {
            // Registered before its body is checked, so that it can call itself.
            self.functions.push(Function {
                name: name.text.clone(),
                params: params.clone(),
                returns_num: function.returns_num,
                body: FunctionBody::Block { statements: Vec::new(), calls_itself: false },
            });
            let statements = self.statements(&function.body)?;
            self.functions.pop();
            if function.returns_num && !always_returns(&statements) {
                return fail(
                    name.span,
                    format!("function `{}` can finish without returning a num", name.text),
                );
            }
            let calls_itself = self.current.as_ref().is_some_and(|current| current.calls_itself);
            FunctionBody::Block { statements, calls_itself }
        };
        self.current = None;
        self.functions.push(Function {
            name: name.text.clone(),
            params,
            returns_num: function.returns_num,
            body,
        });
        Ok(())
    }

    /// The body of a `[stdcall]` function, which is always a single hook.
    fn binding(&mut self, function: &ast::Function) -> Result<Hook> {
        use ast::{ExprKind, StmtKind};
        let expected = if function.returns_num { HOOK_RETURN } else { HOOK_VOID };
        if let [statement] = &function.body[..] {
            let call = match &statement.kind {
                StmtKind::Call(call) if !function.returns_num => Some(call),
                StmtKind::Return(Some(ast::Expr { kind: ExprKind::Call(call), .. }))
                    if function.returns_num =>
                {
                    Some(call)
                }
                _ => None,
            };
            if let Some(call) = call.filter(|call| call.name.text == expected) {
                return self.hook(call);
            }
        }
        let statement = if function.returns_num { format!("return {expected}") } else { expected.into() };
        fail(
            function.name.span,
            format!(
                "`{}` is a [stdcall] function, so its body must be a single `{statement}(...);` (remove \
                 `[stdcall]` to make it a normal function)",
                function.name.text
            ),
        )
    }

    fn statements(&mut self, statements: &[ast::Stmt]) -> Result<Vec<Stmt>> {
        statements.iter().map(|statement| self.statement(statement)).collect()
    }

    fn statement(&mut self, statement: &ast::Stmt) -> Result<Stmt> {
        use ast::StmtKind;
        Ok(match &statement.kind {
            StmtKind::Declare { name, value } => {
                check_reserved(name, &["__", "id_"])?;
                if self.find_param(&name.text).is_some() {
                    return fail(name.span, format!("variable `{}` already exists", name.text));
                }
                if let Some(VarId(other)) = self.find_variable(&name.text) {
                    let mut message = format!("variable `{}` already exists", name.text);
                    if self.variables[other].scope == Scope::Stage {
                        message += ": the stage's script declares it, and shares it with every sprite";
                    }
                    return fail(name.span, message);
                }
                // Checked before the name exists, so that a variable cannot be used in its own declaration.
                let value = self.expect(value, Type::Num)?;
                let scope = self.current.as_ref().map_or(Scope::TopLevel, |f| Scope::Function(f.id));
                self.variables.push(Variable { name: name.text.clone(), scope });
                Stmt::Set(VarId(self.variables.len() - 1), value)
            }
            StmtKind::Assign { name, value } => {
                if self.find_param(&name.text).is_some() {
                    return fail(name.span, format!("cannot assign to parameter `{}`", name.text));
                }
                let Some(variable) = self.find_variable(&name.text) else {
                    return fail(name.span, format!("variable `{}` does not exist", name.text));
                };
                Stmt::Set(variable, self.expect(value, Type::Num)?)
            }
            StmtKind::Call(call) => match self.call(call)? {
                (Callee::Function(id), args) => {
                    let function = &self.functions[id.0];
                    if function.returns_num && matches!(function.body, FunctionBody::Binding(_)) {
                        return fail(
                            call.name.span,
                            format!("the value of `{}` is not used", call.name.text),
                        );
                    }
                    Stmt::Call(Call { function: id, args, span: call.name.span })
                }
                (Callee::Hook(_), _) if call.name.text == HOOK_RETURN => {
                    return fail(call.name.span, format!("the value of `{HOOK_RETURN}` is not used"));
                }
                (Callee::Hook(hook), _) => Stmt::Hook(hook),
            },
            StmtKind::Return(value) => Stmt::Return(self.return_value(value.as_ref(), statement.span)?),
            StmtKind::If { condition, body } => {
                Stmt::If(self.expect(condition, Type::Bool)?, self.statements(body)?)
            }
            StmtKind::While { condition, body } => {
                Stmt::While(self.expect(condition, Type::Bool)?, self.statements(body)?)
            }
        })
    }

    fn return_value(&mut self, value: Option<&ast::Expr>, statement: Span) -> Result<Option<Expr>> {
        match (value, &self.current) {
            (None, Some(function)) if function.returns_num => {
                fail(statement, format!("`{}` must return a num", function.name))
            }
            (None, _) => Ok(None),
            (Some(value), None) => fail(value.span, "cannot return a value outside a function"),
            (Some(value), Some(function)) if !function.returns_num => {
                fail(value.span, format!("`{}` does not return a value", function.name))
            }
            (Some(value), Some(_)) => self.expect(value, Type::Num).map(Some),
        }
    }

    fn expect(&mut self, expr: &ast::Expr, expected: Type) -> Result<Expr> {
        let (checked, ty) = self.expr(expr)?;
        if ty != expected {
            return fail(expr.span, format!("expected {expected}, found {ty}"));
        }
        Ok(checked)
    }

    fn expr(&mut self, expr: &ast::Expr) -> Result<(Expr, Type)> {
        use ast::ExprKind;
        Ok(match &expr.kind {
            ExprKind::Number(value) => (Expr::Number(*value), Type::Num),
            ExprKind::Text(value) => (Expr::Text(value.clone()), Type::Str),
            ExprKind::Variable(name) => {
                if let Some((index, ty)) = self.find_param(name) {
                    (Expr::Param(index), ty)
                } else if let Some(variable) = self.find_variable(name) {
                    (Expr::Variable(variable), Type::Num)
                } else {
                    return fail(expr.span, format!("variable `{name}` does not exist"));
                }
            }
            ExprKind::Call(call) => {
                let (callee, args) = self.call(call)?;
                let returns_num = match &callee {
                    Callee::Function(id) => self.functions[id.0].returns_num,
                    Callee::Hook(_) => call.name.text == HOOK_RETURN,
                };
                if !returns_num {
                    return fail(expr.span, format!("`{}` does not return a value", call.name.text));
                }
                let value = match callee {
                    Callee::Function(id) => Expr::Call(Call { function: id, args, span: call.name.span }),
                    Callee::Hook(hook) => Expr::Hook(hook),
                };
                (value, Type::Num)
            }
            ExprKind::Negate(operand) => {
                (Expr::Negate(Box::new(self.expect(operand, Type::Num)?)), Type::Num)
            }
            ExprKind::Not(operand) => (Expr::Not(Box::new(self.expect(operand, Type::Bool)?)), Type::Bool),
            ExprKind::Binary { op, left, right } => {
                use BinaryOp::{Add, And, Divide, Modulo, Multiply, Or, Subtract};
                let (operands, result) = match op {
                    Add | Subtract | Multiply | Divide | Modulo => (Type::Num, Type::Num),
                    And | Or => (Type::Bool, Type::Bool),
                    _ => (Type::Num, Type::Bool),
                };
                let left = self.expect(left, operands)?;
                let right = self.expect(right, operands)?;
                (Expr::Binary(*op, Box::new(left), Box::new(right)), result)
            }
        })
    }

    /// Resolves a call. The arguments of a hook are already part of it, so its list is empty.
    fn call(&mut self, call: &ast::Call) -> Result<(Callee, Vec<Expr>)> {
        let name = &call.name;
        if name.text == HOOK_VOID || name.text == HOOK_RETURN {
            return Ok((Callee::Hook(self.hook(call)?), Vec::new()));
        }
        let mut args = Vec::new();
        let mut types = Vec::new();
        for arg in &call.args {
            let (arg, ty) = self.expr(arg)?;
            args.push(arg);
            types.push(ty);
        }
        let Some(id) = self.find_function(&name.text, &types) else {
            let mut message = format!("function `{}` does not exist", signature(&name.text, types));
            let similar: Vec<String> = self
                .functions
                .iter()
                .filter(|function| function.name == name.text)
                .map(|function| format!("`{}`", function.signature()))
                .collect();
            if !similar.is_empty() {
                message += &format!("; there is {}", similar.join(" and "));
            } else if self.declared.contains(name.text.as_str()) {
                message = format!("`{0}` is declared further down; move `fn {0}` above this line", name.text);
            }
            return fail(name.span, message);
        };
        if let Some(current) = &mut self.current
            && current.id == id
        {
            current.calls_itself = true;
        }
        if let FunctionBody::Binding(hook) = &self.functions[id.0].body {
            for slot in &hook.slots {
                if let (SlotKind::Field(choices) | SlotKind::Menu(_, choices), Expr::Param(index)) =
                    (&slot.kind, &slot.value)
                {
                    check_choice(&args[*index], choices, call.args[*index].span)?;
                }
            }
        }
        Ok((Callee::Function(id), args))
    }

    /// Reads the arguments of a hook call:
    /// `opcode, (key, value | "FIELD_BEGIN", choices.., "FIELD_END", "fields", key, value
    ///         | "FIELD_BEGIN", choices.., "FIELD_END", "inputs", menu opcode, key, value)..`
    fn hook(&mut self, call: &ast::Call) -> Result<Hook> {
        let mut args = HookArgs { args: call.args.iter(), call: call.name.span };
        let opcode = args.literal("the opcode of a Scratch block")?.0;
        let mut slots: Vec<Slot> = Vec::new();
        while let Some((word, word_span)) = args.next_literal("the name of an input")? {
            let mut choices = None;
            if word == "FIELD_BEGIN" {
                let mut names = BTreeSet::new();
                loop {
                    match args.literal("a menu option or \"FIELD_END\"")?.0 {
                        end if end == "FIELD_END" => break,
                        name => names.insert(name),
                    };
                }
                if names.is_empty() {
                    return fail(word_span, "this menu has no options");
                }
                let (area, area_span) = args.literal("\"inputs\" or \"fields\"")?;
                choices = Some(match area.as_str() {
                    "fields" => SlotKind::Field(names),
                    "inputs" => SlotKind::Menu(args.literal("the opcode of the menu block")?.0, names),
                    _ => return fail(area_span, "expected \"inputs\" or \"fields\""),
                });
            }
            let (key, key_span) = match choices {
                Some(_) => args.literal("the name of the menu")?,
                None => (word, word_span),
            };
            if slots.iter().any(|slot| slot.key == key) {
                return fail(key_span, format!("\"{key}\" is already set"));
            }
            let Some(value) = args.args.next() else {
                return fail(key_span, format!("\"{key}\" has no value"));
            };
            let (checked, ty) = self.expr(value)?;
            let kind = choices.unwrap_or(SlotKind::Input(ty));
            if let SlotKind::Field(choices) | SlotKind::Menu(_, choices) = &kind {
                // Inside a binding, a parameter stands for whatever each call passes, which is checked there.
                let filled_in_later = self.current.as_ref().is_some_and(|function| function.is_binding)
                    && matches!(checked, Expr::Param(_));
                if !filled_in_later {
                    check_choice(&checked, choices, value.span)?;
                }
            }
            slots.push(Slot { key, kind, value: checked });
        }
        Ok(Hook { opcode, slots })
    }

    fn find_param(&self, name: &str) -> Option<(usize, Type)> {
        let params = &self.current.as_ref()?.params;
        params.iter().position(|(param, _)| param == name).map(|index| (index, params[index].1))
    }

    fn find_variable(&self, name: &str) -> Option<VarId> {
        let here = self.current.as_ref().map(|function| function.id);
        self.variables
            .iter()
            .position(|variable| {
                variable.name == name
                    && match variable.scope {
                        Scope::Stage | Scope::TopLevel => true,
                        Scope::Function(id) => Some(id) == here,
                    }
            })
            .map(VarId)
    }

    fn find_function(&self, name: &str, args: &[Type]) -> Option<FunctionId> {
        self.functions
            .iter()
            .position(|function| {
                function.name == name && function.params.iter().map(|(_, ty)| ty).eq(args.iter())
            })
            .map(FunctionId)
    }
}

/// The arguments of a hook call, which are mostly string literals describing the block.
struct HookArgs<'a> {
    args: std::slice::Iter<'a, ast::Expr>,
    call: Span,
}

impl HookArgs<'_> {
    fn next_literal(&mut self, what: &str) -> Result<Option<(String, Span)>> {
        match self.args.next() {
            None => Ok(None),
            Some(ast::Expr { kind: ast::ExprKind::Text(text), span, .. }) => Ok(Some((text.clone(), *span))),
            Some(other) => fail(other.span, format!("expected {what}, as a string literal")),
        }
    }

    fn literal(&mut self, what: &str) -> Result<(String, Span)> {
        match self.next_literal(what)? {
            Some(literal) => Ok(literal),
            None => fail(self.call, format!("this call ends before {what}")),
        }
    }
}

/// Menu options are fixed when the project is built, so they have to be literals from the list.
fn check_choice(value: &Expr, choices: &BTreeSet<String>, span: Span) -> Result<()> {
    let text = match value {
        Expr::Text(text) => text.clone(),
        Expr::Number(value) => number_text(*value),
        _ => return fail(span, "this value picks a menu option, so it must be written as a literal"),
    };
    if choices.contains(&text) {
        return Ok(());
    }
    let list: Vec<String> = choices.iter().map(|choice| format!("\"{choice}\"")).collect();
    fail(span, format!("\"{text}\" is not valid here; expected one of {}", list.join(", ")))
}

fn check_reserved(name: &ast::Name, prefixes: &[&str]) -> Result<()> {
    match prefixes.iter().find(|prefix| name.text.starts_with(**prefix)) {
        Some(prefix) => fail(name.span, format!("names starting with `{prefix}` are reserved")),
        None => Ok(()),
    }
}

/// `if` and `while` bodies may be skipped, so only a `return` directly in the list counts.
fn always_returns(statements: &[Stmt]) -> bool {
    statements.iter().any(|statement| matches!(statement, Stmt::Return(_)))
}

fn signature(name: &str, params: impl IntoIterator<Item = Type>) -> String {
    let params: Vec<String> = params.into_iter().map(|ty| ty.to_string()).collect();
    format!("{name}({})", params.join(", "))
}

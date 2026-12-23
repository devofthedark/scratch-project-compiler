//! The program as written, before names and types are checked.

use crate::diagnostics::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ParamType {
    Num,
    Str,
}

#[derive(Debug)]
pub enum Item {
    Function(Function),
    Statement(Stmt),
}

#[derive(Debug)]
pub struct Function {
    pub name: Name,
    pub params: Vec<Param>,
    pub returns_num: bool,
    pub stdcall: bool,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug)]
pub struct Param {
    pub name: Name,
    pub ty: ParamType,
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug)]
pub enum StmtKind {
    Declare { name: Name, value: Expr },
    Assign { name: Name, value: Expr },
    Call(Call),
    Return(Option<Expr>),
    If { condition: Expr, body: Vec<Stmt> },
    While { condition: Expr, body: Vec<Stmt> },
}

#[derive(Debug)]
pub struct Call {
    pub name: Name,
    pub args: Vec<Expr>,
}

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    /// Height of the tree below this node. The parser limits it, so later stages can recurse safely.
    pub depth: usize,
}

#[derive(Debug)]
pub enum ExprKind {
    Number(f64),
    Text(String),
    Variable(String),
    Call(Call),
    Negate(Box<Expr>),
    Not(Box<Expr>),
    Binary { op: BinaryOp, left: Box<Expr>, right: Box<Expr> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    And,
    Or,
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterEqual,
    LessEqual,
}

impl BinaryOp {
    /// The operator for a symbol, and how tightly it binds.
    pub fn from_symbol(symbol: &str) -> Option<(BinaryOp, u8)> {
        Some(match symbol {
            "||" => (BinaryOp::Or, 1),
            "&&" => (BinaryOp::And, 2),
            "==" => (BinaryOp::Equal, 3),
            "!=" => (BinaryOp::NotEqual, 3),
            ">" => (BinaryOp::Greater, 4),
            "<" => (BinaryOp::Less, 4),
            ">=" => (BinaryOp::GreaterEqual, 4),
            "<=" => (BinaryOp::LessEqual, 4),
            "+" => (BinaryOp::Add, 5),
            "-" => (BinaryOp::Subtract, 5),
            "*" => (BinaryOp::Multiply, 6),
            "/" => (BinaryOp::Divide, 6),
            "%" => (BinaryOp::Modulo, 6),
            _ => return None,
        })
    }
}

/// How a number is written inside a Scratch project: never with an exponent, and without losing precision.
pub fn number_text(value: f64) -> String {
    value.to_string()
}

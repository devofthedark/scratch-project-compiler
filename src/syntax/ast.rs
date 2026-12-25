//! The program as written, before names and types are checked.

use std::fmt;

use crate::diagnostics::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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

/// A type as it is written.
#[derive(Debug, Clone)]
pub enum TypeName {
    Plain(Type),
    Struct(Name),
}

#[derive(Debug, Clone)]
pub enum Item {
    Struct(Struct),
    Function(Function),
    Event(Event),
    /// Only declarations of variables are allowed here, which is checked later to give a better error.
    Statement(Stmt),
}

/// `struct name { fields }`
#[derive(Debug, Clone)]
pub struct Struct {
    pub name: Name,
    pub fields: Vec<Field>,
}

/// `num x;`, or `num x = 1;` for a field that can be left out.
#[derive(Debug, Clone)]
pub struct Field {
    pub name: Name,
    pub ty: TypeName,
    pub default: Option<Expr>,
}

/// `on name(args) { body }`
#[derive(Debug, Clone)]
pub struct Event {
    pub name: Name,
    pub args: Vec<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: Name,
    pub params: Vec<Param>,
    pub returns: Option<TypeName>,
    pub stdcall: bool,
    /// Whether it is marked `[no_refresh]`. Never together with `stdcall`.
    pub no_refresh: bool,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

/// A parameter of a function.
#[derive(Debug, Clone)]
pub struct Param {
    pub name: Name,
    pub ty: TypeName,
    /// Whether it is a list of these, as in `num[] scores`.
    pub is_list: bool,
    /// Whether the function can change what it is given, as in `ref num score`.
    pub is_ref: bool,
}

/// What an assignment changes: `name`, `name[index]`, or a field of either, as in `name[index].a.b`.
#[derive(Debug, Clone)]
pub struct Place {
    pub name: Name,
    pub index: Option<Expr>,
    pub fields: Vec<Name>,
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    /// `ty` is missing after `let`, which takes the type of the value. For a list, it is the type of the items.
    Declare {
        name: Name,
        ty: Option<TypeName>,
        /// Whether the type is written with `[]`.
        is_list: bool,
        value: Expr,
    },
    /// With an operator, `place += value;` or `place++;`, where the value is 1.
    Assign {
        place: Place,
        op: Option<BinaryOp>,
        value: Expr,
    },
    Call(Call),
    /// Leaves the innermost loop.
    Break,
    /// Goes on to the next round of the innermost loop.
    Continue,
    Return(Option<Expr>),
    If {
        condition: Expr,
        body: Vec<Stmt>,
        /// Empty without an `else`. An `else if` is another `If` in here.
        otherwise: Vec<Stmt>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    /// `for (start; condition; step) { body }`
    For {
        /// Creates or sets a variable.
        start: Box<Stmt>,
        condition: Expr,
        /// Runs after each round. Never a declaration or `return`.
        step: Box<Stmt>,
        body: Vec<Stmt>,
    },
}

#[derive(Debug, Clone)]
pub struct Call {
    pub name: Name,
    pub args: Vec<Expr>,
    /// For each argument, the field in front of it, as in `Point(x: 1)`. Only structs can have those.
    pub labels: Vec<Option<Name>>,
    /// Whether it is written as `x.f(y)`, which means `f(x, y)`.
    pub is_method: bool,
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    /// Height of the tree below this node. The parser limits it, because later stages use recursion.
    pub depth: usize,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Number(f64),
    Text(String),
    Bool(bool),
    Variable(String),
    /// `[a, b, c]`, which is only allowed where a list is declared.
    List(Vec<Expr>),
    /// `list[index]`
    Item {
        list: Name,
        index: Box<Expr>,
    },
    /// `object.field`
    Field {
        object: Box<Expr>,
        field: Name,
    },
    /// Includes the conversions `num(...)` and `str(...)`, whose names are keywords, and `Name(...)` for a new struct.
    Call(Call),
    Negate(Box<Expr>),
    Not(Box<Expr>),
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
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

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinaryOp::Add => "+",
            BinaryOp::Subtract => "-",
            BinaryOp::Multiply => "*",
            BinaryOp::Divide => "/",
            BinaryOp::Modulo => "%",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
            BinaryOp::Equal => "==",
            BinaryOp::NotEqual => "!=",
            BinaryOp::Greater => ">",
            BinaryOp::Less => "<",
            BinaryOp::GreaterEqual => ">=",
            BinaryOp::LessEqual => "<=",
        })
    }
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

//! The program as written, before names and types are checked.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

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

/// A file with code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct File {
    /// Where its places start. See `imports::Files`.
    pub start: usize,
    /// Whether the stage has it, and this is about a sprite.
    pub from_stage: bool,
}

/// Where something is declared, and which files can use it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Home {
    pub file: File,
    /// Whether only this file can use it.
    pub is_private: bool,
}

impl Home {
    /// The same for something of the stage, as sprites see it.
    pub fn of_stage(self) -> Home {
        Home { file: File { from_stage: true, ..self.file }, ..self }
    }

    pub fn is_for(self, file: File) -> bool {
        !self.is_private || self.file == file
    }

    /// Whether two things with the same name cannot have these homes, because a file could mean both of them.
    pub fn clashes(self, other: Home) -> bool {
        self.file == other.file || !self.is_private && !other.is_private
    }
}

/// A type as it is written.
#[derive(Debug, Clone)]
pub enum TypeName {
    Plain(Type),
    /// The name of a struct or enum.
    Named(Name),
    /// A struct for every type with the ones that it is for, as in `Pair<num, str>`.
    Of(Name, Vec<TypeName>),
    /// A list of lists of these, as in `num[][]`.
    Grid(Box<TypeName>),
}

impl TypeName {
    /// Where the name of a struct or enum is.
    pub fn span(&self) -> Option<Span> {
        self.name().map(|name| name.span)
    }

    /// The name of the struct or enum in it. For one like `Pair<A, B>`, that is `Pair`.
    pub fn name(&self) -> Option<&Name> {
        match self {
            TypeName::Plain(_) => None,
            TypeName::Named(name) | TypeName::Of(name, _) => Some(name),
            TypeName::Grid(row) => row.name(),
        }
    }

    /// All names in it, which includes the ones between `<` and `>`.
    pub fn names(&self) -> Vec<&Name> {
        let mut names: Vec<&Name> = self.name().into_iter().collect();
        match self {
            TypeName::Of(_, types) => names.extend(types.iter().flat_map(TypeName::names)),
            TypeName::Grid(row) => names = row.names(),
            _ => {}
        }
        names
    }

    pub fn mentions(&self, name: &str) -> bool {
        self.names().iter().any(|other| other.text == name)
    }
}

/// How a script writes it.
impl fmt::Display for TypeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeName::Plain(ty) => write!(f, "{ty}"),
            TypeName::Named(name) => f.write_str(&name.text),
            TypeName::Of(name, types) => {
                let types: Vec<String> = types.iter().map(TypeName::to_string).collect();
                write!(f, "{}<{}>", name.text, types.join(", "))
            }
            TypeName::Grid(row) => write!(f, "{row}[][]"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Item {
    /// `import "path";`, with the path as the name
    Import(Name),
    Struct(Struct),
    Enum(Enum),
    Function(Function),
    Event(Event),
    /// Only declarations of variables and constants are allowed here, which is checked later to give a better error.
    Statement(Box<Stmt>, Home),
}

/// `struct name { fields }`
#[derive(Debug, Clone)]
pub struct Struct {
    pub name: Name,
    pub home: Home,
    /// The names that stand for any type, as in `struct Pair<A, B> { ... }`.
    pub types: Vec<Name>,
    pub fields: Vec<Field>,
}

/// `enum name { values }`
#[derive(Debug, Clone)]
pub struct Enum {
    pub name: Name,
    pub home: Home,
    pub values: Vec<Name>,
}

/// `num x;`, or `num x = 1;` for a field that can be left out.
#[derive(Debug, Clone)]
pub struct Field {
    pub name: Name,
    pub ty: TypeName,
    /// Whether it is a list of these, as in `num[] scores;`.
    pub is_list: bool,
    pub default: Option<Expr>,
}

/// `on name(args) { body }`
#[derive(Debug, Clone)]
pub struct Event {
    pub name: Name,
    pub home: Home,
    pub args: Vec<Expr>,
    /// The values that come with a message, which are behind all of `args`.
    pub params: Vec<Param>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: Name,
    pub home: Home,
    /// The names that stand for any type, as in `fn first<T>(...)`.
    pub types: Vec<Name>,
    pub params: Vec<Param>,
    pub returns: Option<TypeName>,
    /// Whether it returns a list of these.
    pub returns_list: bool,
    pub stdcall: bool,
    /// Whether it is marked `[no_refresh]`. Never together with `stdcall`.
    pub no_refresh: bool,
    pub body: Vec<Stmt>,
    /// The names of the variables that `body` sets, which can be parameters.
    pub changed: BTreeSet<String>,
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
    /// What it is if a call leaves it out, as in `num height = 10`.
    pub default: Option<Expr>,
}

/// `name`, or a field of it, as in `name.a.b`.
#[derive(Debug, Clone)]
pub struct Path {
    pub name: Name,
    pub fields: Vec<Name>,
}

impl Path {
    /// The same as a value.
    pub fn expr(&self) -> Expr {
        let name = Expr { kind: ExprKind::Variable(self.name.text.clone()), span: self.name.span, depth: 0 };
        self.fields.iter().fold(name, |object, field| Expr {
            span: object.span.to(field.span),
            depth: object.depth + 1,
            kind: ExprKind::Field { object: Box::new(object), field: field.clone() },
        })
    }

    /// How the script writes its first fields, as in `name.a`.
    pub fn text(&self, fields: usize) -> String {
        self.name.text.clone() + &fields_text(&self.fields[..fields])
    }

    pub fn span(&self) -> Span {
        self.fields.last().map_or(self.name.span, |field| self.name.span.to(field.span))
    }
}

/// How the script writes these behind something, as in `.a.b`.
pub fn fields_text(fields: &[Name]) -> String {
    fields.iter().map(|field| format!(".{}", field.text)).collect()
}

/// What an assignment changes: `path`, `path[index]`, `path[index][column]`, or a field of an item, as in
/// `path[index].a.b`.
#[derive(Debug, Clone)]
pub struct Place {
    pub path: Path,
    pub index: Option<Expr>,
    /// Only for a list in a list, and only with an index.
    pub column: Option<Box<Expr>>,
    /// The fields between the index and the column.
    pub between: Vec<Name>,
    /// The ones after the index and column.
    pub fields: Vec<Name>,
}

/// How a variable outlasts the green flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// `keep`: until someone closes the project.
    Keep,
    /// `cloud`: on Scratch's servers, for everyone who uses the project.
    Cloud,
}

impl fmt::Display for Kept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kept::Keep => "keep",
            Kept::Cloud => "cloud",
        })
    }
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
        /// The word in front of it, if there is one, and where that is.
        kept: Option<(Kept, Span)>,
    },
    /// `const name = value;`
    Constant {
        name: Name,
        ty: Option<TypeName>,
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
    /// Leaves the loop with this name, or the innermost one.
    Break(Option<Name>),
    /// Goes on to the next round of the loop with this name, or of the innermost one.
    Continue(Option<Name>),
    /// `name: body`, where the body is a loop.
    Labeled {
        label: Name,
        body: Box<Stmt>,
    },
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
    /// `do { body } while (condition);`
    DoWhile {
        body: Vec<Stmt>,
        condition: Expr,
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
    ForEach(ForEach),
    /// `repeat (count) { body }`
    Repeat {
        count: Expr,
        body: Vec<Stmt>,
        /// Whether a `break` can leave it. One for a loop around it does that too, and so does a `continue`.
        has_break: bool,
    },
    /// `switch (value) { cases else { otherwise } }`
    Switch {
        value: Expr,
        cases: Vec<Case>,
        otherwise: Option<Vec<Stmt>>,
    },
}

/// `for (let index, name in list) { body }`
#[derive(Debug, Clone)]
pub struct ForEach {
    /// The number of the item, if the loop has a name for it.
    pub index: Option<Name>,
    pub name: Name,
    /// Missing after `let`.
    pub ty: Option<TypeName>,
    pub is_list: bool,
    /// Whether it is the item itself, as in `for (ref name in list)`, and not a copy.
    pub is_ref: bool,
    /// For `for (let name in list..end)`, the first number.
    pub list: Expr,
    /// The number after the last one.
    pub end: Option<Expr>,
    pub body: Vec<Stmt>,
}

/// `case a, b { body }`
#[derive(Debug, Clone)]
pub struct Case {
    pub values: Vec<Expr>,
    pub body: Vec<Stmt>,
}

/// `case a, b { value }`
#[derive(Debug, Clone)]
pub struct Choice {
    pub values: Vec<Expr>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub name: Name,
    /// For a new struct, what is between `<` and `>`, as in `Stack<num>([])`.
    pub types: Vec<TypeName>,
    pub args: Vec<Expr>,
    /// For each argument, the name of the field or parameter in front of it, as in `Point(x: 1)`.
    pub labels: Vec<Option<Name>>,
    /// Whether it is written as `x.f(y)`, which means `f(x, y)`.
    pub is_method: bool,
    /// The position of the struct that it creates, if the name alone does not show that. See `sema::templates`, which is
    /// what sets it.
    pub made: Made,
}

/// The position of a struct, or nothing. The checker sets it in a script that it only reads otherwise.
#[derive(Debug)]
pub struct Made(AtomicUsize);

impl Made {
    const NOTHING: usize = usize::MAX;

    pub fn get(&self) -> Option<usize> {
        Some(self.0.load(Ordering::Relaxed)).filter(|index| *index != Self::NOTHING)
    }

    pub fn set(&self, index: Option<usize>) {
        self.0.store(index.unwrap_or(Self::NOTHING), Ordering::Relaxed);
    }
}

impl Default for Made {
    fn default() -> Self {
        Made(AtomicUsize::new(Self::NOTHING))
    }
}

impl Clone for Made {
    fn clone(&self) -> Self {
        Made(AtomicUsize::new(self.0.load(Ordering::Relaxed)))
    }
}

impl Call {
    pub fn new(name: Name, args: Vec<Expr>, labels: Vec<Option<Name>>) -> Self {
        Call { name, types: Vec::new(), args, labels, is_method: false, made: Made::default() }
    }
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    /// Height of the tree below this node. The parser limits it, because later stages use recursion.
    pub depth: usize,
}

impl Expr {
    /// The path that this is, if it is one.
    pub fn path(&self) -> Option<Path> {
        let mut fields = Vec::new();
        let mut inner = self;
        while let ExprKind::Field { object, field } = &inner.kind {
            fields.push(field.clone());
            inner = object;
        }
        fields.reverse();
        match &inner.kind {
            ExprKind::Variable(text) => {
                Some(Path { name: Name { text: text.clone(), span: inner.span }, fields })
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Number {
        value: f64,
        /// Whether it is written with a `.`, as in `1.0`. Only `random` cares.
        has_point: bool,
    },
    Text(String),
    Bool(bool),
    Variable(String),
    /// `[a, b, c]`
    List(Vec<Expr>),
    /// `list[index]`. For `list[index][column]`, the list is another one of these.
    Item {
        list: Box<Expr>,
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
    /// `condition ? yes : no`
    Choose {
        condition: Box<Expr>,
        yes: Box<Expr>,
        no: Box<Expr>,
    },
    /// `switch (value) { cases else { otherwise } }`, with a value in each `{ }`.
    Switch {
        value: Box<Expr>,
        cases: Vec<Choice>,
        otherwise: Option<Box<Expr>>,
    },
    /// What a variable starts from if nothing is written, as in `num x;`.
    Nothing,
    /// What a parameter is if a call leaves it out, but not the ones after it, and the file that says so. The parser
    /// never makes these.
    Default(Box<Expr>, File),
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
    /// Whether this is `<`, `>`, `<=` or `>=`.
    pub fn is_order(self) -> bool {
        use BinaryOp::{Greater, GreaterEqual, Less, LessEqual};
        matches!(self, Greater | Less | GreaterEqual | LessEqual)
    }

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

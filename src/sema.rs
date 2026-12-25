//! Checks names and types, and resolves every name to the thing it refers to.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::blocks::{self, SlotShape};
use crate::diagnostics::{Result, Span, fail};
use crate::letters::is_caseless;
pub use crate::syntax::ast::Type;
use crate::syntax::ast::{self, BinaryOp, Kept, number_text};

const HOOK_VOID: &str = "__scratch_stdcall_hook_void";
const HOOK_RETURN: &str = "__scratch_stdcall_hook_return";

/// Sent by the compiler to start the `on started` blocks when they have to wait for something.
pub const STARTED_MESSAGE: &str = "on started";

/// Waits for a condition. It is not in the library, because a call in the condition has to run again for each check.
const WAIT_UNTIL: &str = "wait_until";

/// The functions of the library that send a message. With values behind its name, they are part of the language.
const SEND_FUNCTIONS: [&str; 2] = ["send", "send_and_wait"];

/// Show or hide the value of a variable or list on the stage. They are not in the library, because no function there can
/// take the variable itself.
const SHOW: &str = "show";
const HIDE: &str = "hide";

const NO_LISTS_IN_MESSAGES: &str = "a message cannot bring a list; put it in the stage's script, outside every `{ }`, where every sprite can use it";

const EVENTS: [&str; 8] =
    ["started", "clicked", "cloned", "key_pressed", "received", "backdrop", "timer_above", "loudness_above"];

/// Scratch ignores all others.
const MAX_CLOUD_VARIABLES: usize = 10;

/// Functions that are part of the language, besides the conversions `num` and `str`, which are keywords.
const BUILT_IN: [&str; 1] = ["is_num"];

/// These read the lists in `letters`, and are only there for the library.
const PLACE_IN_ALPHABET: &str = "__place_in_alphabet";
const LOWER_LETTER: &str = "__lower_letter";
const UPPER_LETTER: &str = "__upper_letter";

/// Functions whose first argument is a list, and examples of the other arguments.
const LIST_FUNCTIONS: [(&str, &[&str]); 7] = [
    ("add", &["value"]),
    ("clear", &[]),
    ("contains", &["value"]),
    ("index_of", &["value"]),
    ("insert", &["0", "value"]),
    ("length", &[]),
    ("remove", &["0"]),
];

/// The ones of these that can also look at one field of every item, as in `index_of(enemies.name, "Bo")`.
const FIELD_FUNCTIONS: [&str; 2] = ["contains", "index_of"];

/// Functions of the library that show a text or number, and also take a struct, which they show as `str(...)` does.
pub const SHOW_FUNCTIONS: [&str; 4] = ["say", "say_for", "think", "think_for"];

/// Goes behind the error for a name that a sprite cannot use again.
const SHARED_BY_STAGE: &str = ": the stage's script declares it, and shares it with every sprite";

/// How many values a struct can have, with the ones of the structs in it. Each level could double them otherwise.
const MAX_STRUCT_SIZE: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VarId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionId(pub usize);

/// A type of the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    /// What a single Scratch variable can hold.
    One(Type),
    /// The position of a struct in the script. It takes a Scratch variable for each value in it.
    Struct(usize),
}

#[derive(Debug, Clone)]
struct Struct {
    name: String,
    /// Where its name is, in the script that declares it.
    span: Span,
    fields: Vec<Field>,
    /// What is in it, which includes what is in the structs in it.
    parts: Vec<Part>,
}

#[derive(Debug, Clone)]
struct Field {
    name: String,
    /// For a list, the type of its items.
    ty: Ty,
    is_list: bool,
    /// What it is if it is left out, if it can be. Always written out.
    default: Option<ast::Expr>,
}

/// What a single Scratch variable or list holds.
#[derive(Debug, Clone)]
struct Part {
    /// How to get to it, as in `.a.b`.
    path: String,
    /// For a list, the type of its items.
    ty: Type,
    is_list: bool,
}

/// A list that a path leads to.
struct ListAt {
    /// The Scratch lists that hold it.
    lists: Vec<VarId>,
    /// The type of its items.
    ty: Ty,
    /// How many fields of the path lead to it. The others are fields of its items.
    used: usize,
}

/// What a function takes, or what a call gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Taken {
    /// For a list, the type of its items.
    ty: Ty,
    kind: TakenKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TakenKind {
    Value,
    List,
    /// A value that the function can change. Calls look the same as for `Value`.
    Ref,
}

impl Taken {
    fn is_list(self) -> bool {
        self.kind == TakenKind::List
    }

    /// Whether a function that takes this can be given `arg`.
    fn fits(self, arg: Taken) -> bool {
        self.ty == arg.ty && self.is_list() == arg.is_list()
    }
}

/// A list, a variable or an item of a list that a function uses directly, instead of getting a copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The Scratch variables or lists that hold it.
    pub parts: Vec<VarId>,
    /// Whether it is an item of these lists. Its number is passed like a value.
    pub is_item: bool,
    /// How many values come before it. In a function, these are its parameters in Scratch.
    pub position: usize,
}

/// Where a variable was declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Declared by the stage's script and shared with every sprite.
    Stage,
    /// Outside every function and `on` block.
    TopLevel,
    /// Anywhere in an `on` block. The number is its position in the script.
    Event(usize),
    /// Anywhere in a function.
    Function(FunctionId),
    /// Stands for something that a function uses directly. See `instances`.
    Placeholder(FunctionId),
}

/// A variable or list as the script knows it.
#[derive(Debug)]
struct Binding {
    name: String,
    /// For a list, the type of its items.
    ty: Ty,
    is_list: bool,
    scope: Scope,
    /// The Scratch variables that hold it.
    parts: Vec<VarId>,
}

/// One variable in the project. Blocks that declare the same name and type can share one, as long as they are not
/// inside each other.
#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    /// For a list, the type of its items.
    pub ty: Type,
    pub is_list: bool,
    pub scope: Scope,
    /// Whether it outlasts the green flag. Only for variables outside every function and `on` block.
    pub kept: Option<Kept>,
}

/// A checked script.
#[derive(Debug)]
pub struct Script {
    pub variables: Vec<Variable>,
    pub functions: Vec<Function>,
    /// What the top-level variables start from. Always written out.
    pub initial: Vec<(VarId, Initial)>,
    pub events: Vec<EventScript>,
    /// The messages that the script sends and receives, and where.
    pub sent: Vec<MessageUse>,
    pub received: Vec<MessageUse>,
    /// The written-out names of other things in the project.
    pub names: Vec<NameUse>,
    /// What other targets can see if this is the stage's script.
    pub shared: Shared,
    /// The structs that it declares, but does not use, and where.
    pub unused_structs: Vec<(String, Span)>,
    /// The structs of the stage that it uses, if this is the script of a sprite.
    pub structs_from_stage: BTreeSet<String>,
}

/// A place where a script names something that is not part of it. If there is no such thing, Scratch does nothing.
#[derive(Debug, Clone)]
pub struct NameUse {
    pub kind: NameKind,
    pub name: String,
    pub span: Span,
    /// The name of the function that this is in, if any.
    pub function: Option<Span>,
    /// Whether it is in a function of the stage, though this is the script of a sprite.
    pub from_stage: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameKind {
    Sprite,
    Costume,
    Backdrop,
    /// In `on backdrop(...)`, which does not care about upper and lower case, and only takes names.
    BackdropEvent,
    Sound,
}

impl NameKind {
    /// What the block of a menu holds, and what else it takes.
    fn of_menu(menu: &str) -> Option<(Self, &'static [&'static str])> {
        Some(match menu {
            "control_create_clone_of_menu" => (NameKind::Sprite, &["_myself_"]),
            "motion_glideto_menu" | "motion_goto_menu" | "motion_pointtowards_menu" => {
                (NameKind::Sprite, &["_mouse_", "_random_"])
            }
            "sensing_distancetomenu" => (NameKind::Sprite, &["_mouse_"]),
            "sensing_of_object_menu" => (NameKind::Sprite, &["_stage_"]),
            "sensing_touchingobjectmenu" => (NameKind::Sprite, &["_mouse_", "_edge_"]),
            "looks_costume" => (NameKind::Costume, &["next costume", "previous costume"]),
            "looks_backdrops" => {
                (NameKind::Backdrop, &["next backdrop", "previous backdrop", "random backdrop"])
            }
            "sound_sounds_menu" => (NameKind::Sound, &[]),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub enum Initial {
    Value(Expr),
    List(Vec<Expr>),
}

/// What sprites can use from the stage's script.
#[derive(Debug, Default)]
pub struct Shared {
    structs: Vec<Struct>,
    /// The rest, in the order in which it is declared.
    items: Vec<SharedItem>,
}

#[derive(Debug)]
enum SharedItem {
    /// The name and type of a top-level variable, whether it is a list, and whether it outlasts the green flag.
    Variable(String, Ty, bool, Option<Kept>),
    /// Checked again for every sprite. The blocks of a function have to be in the sprite that uses it.
    Function(ast::Function),
}

/// A message that a script sends or receives.
#[derive(Debug, Clone)]
pub struct MessageUse {
    /// The parts of its name that are written out. What is worked out in between is missing. An `on received` block, and
    /// a message with values, always have the whole name in one part.
    pub name: Vec<Option<String>>,
    /// What comes with it.
    pub values: Vec<MessageValue>,
    pub span: Span,
}

impl MessageUse {
    /// The name, if it is written out.
    pub fn text(&self) -> Option<&str> {
        match &self.name[..] {
            [Some(name)] => Some(name),
            _ => None,
        }
    }
}

/// The type of something that comes with a message. The scripts of two sprites can have different structs with the same
/// name, so this also has the fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageValue {
    pub ty: String,
    parts: Vec<(String, Type)>,
}

/// An `on` block.
#[derive(Debug, Clone)]
pub struct EventScript {
    pub event: Event,
    /// Where it puts the single values that come with its message.
    pub params: Vec<VarId>,
    pub body: Vec<Stmt>,
    /// The functions it calls directly, as indexes.
    pub calls: BTreeSet<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Started,
    Clicked,
    Cloned,
    KeyPressed(String),
    Received(String),
    Backdrop(String),
    TimerAbove(f64),
    LoudnessAbove(f64),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    /// Its name and the types it takes, as in `say(str)`.
    pub signature: String,
    /// What it takes in Scratch. A struct is a parameter for each value in it. `places` are not here.
    pub params: Vec<(String, Type)>,
    /// What it takes in the script.
    types: Vec<Taken>,
    /// The lists and `ref` parameters. These are placeholders, unless `instances` has filled them in.
    pub places: Vec<Place>,
    /// Goes behind the name in the editor if there are several versions of the function, for different places.
    pub instance: String,
    returns: Option<Ty>,
    /// How many single values it returns.
    pub results: usize,
    pub body: FunctionBody,
    /// Comes with the compiler, instead of from the script.
    pub in_library: bool,
    /// Comes from the stage's script, though this is the script of a sprite.
    pub from_stage: bool,
    /// Where the script first calls it, if it comes from the stage.
    pub first_call: Option<Span>,
    /// Whether an `on` block calls it, directly or through other functions.
    pub used: bool,
    /// Where its name is.
    pub span: Span,
    /// Something it uses that the stage does not have.
    sprite_only: Option<String>,
    /// Whether other scripts can run in the middle of it. Without screen refresh they still can, but only once it has
    /// taken half a second.
    pub pauses: bool,
    /// Whether it runs without screen refresh, because it is marked `[no_refresh]`.
    pub no_refresh: bool,
    /// Something it uses that would freeze the project without screen refresh.
    needs_refresh: Option<String>,
    /// The functions it calls directly, as indexes.
    pub calls: BTreeSet<usize>,
}

impl Function {
    /// Whether this is the `contains` of the library, and not one of the script.
    pub fn is_text_search(&self) -> bool {
        self.in_library && self.name == "contains"
    }

    /// Whether it is written in this script.
    pub fn is_own(&self) -> bool {
        !self.in_library && !self.from_stage
    }

    pub fn returns_struct(&self) -> bool {
        matches!(self.returns, Some(Ty::Struct(_)))
    }
}

#[derive(Debug, Clone)]
pub enum FunctionBody {
    /// Becomes a custom block.
    Block { statements: Vec<Stmt>, calls_itself: bool },
    /// A `[stdcall]` function: each call becomes this Scratch block, with the arguments filled in.
    Binding(Hook),
}

#[derive(Debug, Clone)]
pub struct Hook {
    pub opcode: String,
    pub slots: Vec<Slot>,
}

#[derive(Debug, Clone)]
pub struct Slot {
    pub key: String,
    pub kind: SlotKind,
    /// Whether the value is a `num`.
    pub is_number: bool,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub enum SlotKind {
    Input(Type),
    /// A color, such as `#ff0000`.
    Color,
    /// A menu built into the block.
    Field(BTreeSet<String>),
    /// A menu that is a block of its own, with this opcode. Without a list, it takes anything.
    Menu(String, BTreeSet<String>),
    /// The name of a message.
    Message,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub function: FunctionId,
    /// The values that it passes.
    pub args: Vec<Operand>,
    /// What the function uses directly.
    pub places: Vec<Place>,
    /// The name at the call.
    pub span: Span,
}

/// What a statement or call takes.
#[derive(Debug, Clone)]
pub enum Operand {
    One(Expr),
    Struct(StructValue),
}

/// A value for each part of a struct, in order.
#[derive(Debug, Clone)]
pub enum StructValue {
    Variables(Vec<VarId>),
    Params(Range<usize>),
    /// The item with the same index in each of these lists.
    Item(Vec<VarId>, Box<Expr>),
    /// The value of each field, and the positions of the fields in the order in which they are worked out.
    New(Vec<Operand>, Vec<usize>),
    Call(Call),
    /// Some of the values of another struct.
    Part(Box<StructValue>, Range<usize>),
}

/// Something with a value, to look into expressions and structs the same way.
#[derive(Debug, Clone, Copy)]
pub enum Piece<'a> {
    One(&'a Expr),
    Struct(&'a StructValue),
}

impl<'a> From<&'a Expr> for Piece<'a> {
    fn from(expr: &'a Expr) -> Self {
        Piece::One(expr)
    }
}

impl<'a> From<&'a Operand> for Piece<'a> {
    fn from(operand: &'a Operand) -> Self {
        match operand {
            Operand::One(expr) => Piece::One(expr),
            Operand::Struct(value) => Piece::Struct(value),
        }
    }
}

impl<'a> Piece<'a> {
    /// The values that this one is made of.
    pub fn inside(self) -> Vec<Piece<'a>> {
        match self {
            Piece::One(expr) => match expr {
                Expr::Number(_)
                | Expr::Text(_)
                | Expr::Bool(_)
                | Expr::Variable(_)
                | Expr::Param(_)
                | Expr::Length(_) => Vec::new(),
                Expr::Call(call) => call.args.iter().map(Piece::from).collect(),
                Expr::Hook(hook) => hook.slots.iter().map(|slot| Piece::One(&slot.value)).collect(),
                Expr::Negate(value)
                | Expr::Not(value)
                | Expr::Item(_, value)
                | Expr::IsNum(value)
                | Expr::PlaceInAlphabet(value)
                | Expr::Letter(_, value) => vec![Piece::One(value)],
                Expr::Contains(_, value, _) | Expr::IndexOf(_, value, _) => vec![Piece::from(&**value)],
                Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::SameText(left, right) => {
                    vec![Piece::One(left), Piece::One(right)]
                }
                Expr::SameStruct(left, right, _) => vec![Piece::Struct(left), Piece::Struct(right)],
                Expr::Part(value, _) | Expr::StructText(value, _) => vec![Piece::Struct(value)],
            },
            Piece::Struct(value) => match value {
                StructValue::Variables(_) | StructValue::Params(_) => Vec::new(),
                StructValue::Item(_, index) => vec![Piece::One(index)],
                StructValue::New(fields, _) => fields.iter().map(Piece::from).collect(),
                StructValue::Call(call) => call.args.iter().map(Piece::from).collect(),
                StructValue::Part(value, _) => vec![Piece::Struct(value)],
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    /// The Scratch variables that hold something, and its new value. If that is only a field of a struct, also where it is
    /// in the script.
    Set(Vec<VarId>, Operand, Option<Span>),
    /// Adds to a variable. The last part is as in `Set`.
    Change(VarId, Expr, Option<Span>),
    /// Sets a struct with lists in it, or a field that is one. Everything is worked out before anything changes.
    Store(Vec<Stored>),
    /// Replaces everything in a list. If its items are structs, there is a Scratch list for each part of them.
    Fill(Vec<VarId>, Vec<Operand>),
    Add(Vec<VarId>, Operand),
    /// List, index, value.
    Insert(Vec<VarId>, Expr, Operand),
    Replace(Vec<VarId>, Expr, Operand),
    /// `list[index] += value`, or with another operator. The index is only worked out once. Adding to a list of texts
    /// joins them.
    Update(VarId, Expr, BinaryOp, Expr),
    Remove(Vec<VarId>, Expr),
    /// Shows these on the stage, or hides them if this is `false`. They are never placeholders.
    Show(Vec<VarId>, bool),
    /// Sends a message with these values. The call is the one that only sends the message.
    Send {
        message: String,
        values: Vec<Operand>,
        call: Call,
    },
    Call(Call),
    Hook(Hook),
    Break,
    Continue,
    Return(Option<Operand>),
    /// The second list runs if the condition is false.
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    WaitUntil(Expr),
    For {
        start: Box<Stmt>,
        condition: Expr,
        step: Box<Stmt>,
        body: Vec<Stmt>,
        /// Whether `start` creates the variable, so that nothing outside the loop can use it.
        is_own: bool,
    },
}

/// One part of `Stmt::Store`.
#[derive(Debug, Clone)]
pub struct Stored {
    /// The Scratch variables or lists that hold it.
    pub ids: Vec<VarId>,
    pub value: Source,
}

#[derive(Debug, Clone)]
pub enum Source {
    /// For variables.
    Value(Operand),
    /// For lists, all of their items.
    Items(Vec<Operand>),
    /// For lists, the ones that they become a copy of.
    List(Vec<VarId>),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    Text(String),
    Bool(bool),
    Variable(VarId),
    Param(usize),
    Call(Call),
    Hook(Hook),
    Negate(Box<Expr>),
    Not(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Join(Box<Expr>, Box<Expr>),
    /// The first item of a list is number 0.
    Item(VarId, Box<Expr>),
    Length(VarId),
    /// If the items are structs, there is a Scratch list for each part of them.
    Contains(Vec<VarId>, Box<Operand>, Search),
    /// The index of the first equal item, or -1.
    IndexOf(Vec<VarId>, Box<Operand>, Search),
    /// Whether a text can be read as a number.
    IsNum(Box<Expr>),
    /// Where the lists in `letters` have a letter, or 0. Upper and lower case have the same place.
    PlaceInAlphabet(Box<Expr>),
    /// The letter at a place in the alphabet.
    Letter(Case, Box<Expr>),
    /// `==` between two texts.
    SameText(Box<Expr>, Box<Expr>),
    /// `==` between two structs of the same type, with the types of the values in them.
    SameStruct(Box<StructValue>, Box<StructValue>, Vec<Type>),
    /// One of the values of a struct.
    Part(Box<StructValue>, usize),
    /// A struct as text, as in `Point(1, 2)`. These are the texts around its values, so there is one more of them.
    StructText(Box<StructValue>, Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Lower,
    Upper,
}

/// How to look for a value in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Search {
    /// Scratch's own way gives the right answer.
    Scratch,
    /// Scratch would take different texts for the same, such as "A" and "a", or "07" and "7". It also has no way to look
    /// into several lists at once, for a struct with several values.
    Exact,
}

/// Checks one script. `library` declares the functions it can use without declaring them. `stage` is what the
/// stage shares, and is missing for the stage itself.
pub fn check(items: &[ast::Item], library: &[ast::Item], stage: Option<&Shared>) -> Result<Script> {
    let declared = items.iter().filter_map(|item| match item {
        ast::Item::Function(function) => Some(function.name.text.as_str()),
        _ => None,
    });
    let declared_variables = items.iter().filter_map(|item| match item {
        ast::Item::Statement(statement) => match &statement.kind {
            ast::StmtKind::Declare { name, .. } => Some(name.text.as_str()),
            _ => None,
        },
        _ => None,
    });
    let declared_structs = items.iter().filter_map(|item| match item {
        ast::Item::Struct(structure) => Some((structure.name.text.as_str(), structure)),
        _ => None,
    });
    let mut checker = Checker {
        structs: Vec::new(),
        shared_structs: 0,
        variables: Vec::new(),
        bindings: Vec::new(),
        visible: Vec::new(),
        functions: Vec::new(),
        current: None,
        event: None,
        declared: declared.collect(),
        declared_variables: declared_variables.collect(),
        declared_structs: declared_structs.collect(),
        in_library: true,
        from_stage: false,
        is_stage: stage.is_none(),
        calls: BTreeSet::new(),
        pauses: false,
        needs_refresh: None,
        sent: Vec::new(),
        received: Vec::new(),
        names: Vec::new(),
        created: BTreeSet::new(),
    };
    for item in library {
        match item {
            ast::Item::Function(function) => checker.function(function).expect("the library is valid"),
            _ => unreachable!("the library only has functions"),
        }
    }
    checker.in_library = false;
    // After the library, which must not see them.
    if let Some(stage) = stage {
        checker.structs = stage.structs.clone();
        checker.shared_structs = stage.structs.len();
        checker.from_stage = true;
        for item in &stage.items {
            match item {
                SharedItem::Variable(name, ty, is_list, kept) => {
                    let parts = checker.declare(name, *ty, *is_list, Scope::Stage);
                    parts.iter().for_each(|id| checker.variables[id.0].kept = *kept);
                }
                SharedItem::Function(function) => {
                    checker.function(function).expect("it is valid in the stage's script");
                }
            }
        }
        checker.from_stage = false;
        // The stage's own script has these too.
        checker.sent.clear();
    }
    let mut initial = Vec::new();
    let mut events = Vec::new();
    let mut shared = Vec::new();
    for item in items {
        match item {
            ast::Item::Struct(structure) => checker.structure(structure)?,
            ast::Item::Function(function) => {
                checker.function(function)?;
                shared.push(SharedItem::Function(function.clone()));
            }
            ast::Item::Event(event) => events.push(checker.event(event, events.len())?),
            ast::Item::Statement(statement) => {
                initial.extend(checker.top_level(statement)?);
                let Binding { name, ty, is_list, parts, .. } =
                    checker.bindings.last().expect("it was just declared");
                let kept = checker.variables[parts[0].0].kept;
                shared.push(SharedItem::Variable(name.clone(), *ty, *is_list, kept));
            }
        }
    }
    checker.mark_used(&events);
    let used_structs = checker.used_structs();
    let name = |(index, structure): (usize, &Struct)| (index, structure.name.clone(), structure.span);
    let (from_stage, own): (Vec<_>, Vec<_>) =
        checker.structs.iter().enumerate().map(name).partition(|(index, ..)| *index < checker.shared_structs);
    let own = own.into_iter().filter(|(index, ..)| !used_structs.contains(index));
    let unused_structs = own.map(|(_, name, span)| (name, span)).collect();
    let from_stage = from_stage.into_iter().filter(|(index, ..)| used_structs.contains(index));
    let structs_from_stage = from_stage.map(|(_, name, _)| name).collect();
    let Checker { structs, variables, functions, sent, received, names, .. } = checker;
    let shared = Shared { structs, items: shared };
    Ok(Script {
        variables,
        functions,
        initial,
        events,
        sent,
        received,
        names,
        shared,
        unused_structs,
        structs_from_stage,
    })
}

struct Checker<'a> {
    structs: Vec<Struct>,
    /// How many of them are the stage's, which come first.
    shared_structs: usize,
    variables: Vec<Variable>,
    /// Everything declared so far, also in blocks that have ended.
    bindings: Vec<Binding>,
    /// The positions of the ones that exist at this point. Later ones hide earlier ones with the same name.
    visible: Vec<usize>,
    functions: Vec<Function>,
    current: Option<Current>,
    /// The position of the `on` block being checked.
    event: Option<usize>,
    /// Every function name in the script, including the ones that have not been checked yet.
    declared: BTreeSet<&'a str>,
    /// The same for top-level variables.
    declared_variables: BTreeSet<&'a str>,
    /// The same for structs, with what they are.
    declared_structs: BTreeMap<&'a str, &'a ast::Struct>,
    /// Whether the functions being checked are the ones of the library.
    in_library: bool,
    /// Whether they are functions of the stage, in the script of a sprite.
    from_stage: bool,
    is_stage: bool,
    /// The functions called so far by the current function or `on` block.
    calls: BTreeSet<usize>,
    /// Whether anything so far in the current function lets other scripts run.
    pauses: bool,
    /// The first thing in the current function that would freeze the project without screen refresh.
    needs_refresh: Option<String>,
    sent: Vec<MessageUse>,
    received: Vec<MessageUse>,
    names: Vec<NameUse>,
    /// The structs that something creates, by position.
    created: BTreeSet<usize>,
}

/// The function being checked.
struct Current {
    id: FunctionId,
    name: String,
    params: Vec<Param>,
    returns: Option<Ty>,
    is_binding: bool,
    no_refresh: bool,
    calls_itself: bool,
    sprite_only: Option<String>,
    /// The first list it declares.
    list: Option<ast::Name>,
}

struct Param {
    name: String,
    ty: Ty,
    /// The position of its first value among the parameters in Scratch.
    start: usize,
}

/// What a call refers to. A few calls to library functions turn into a hook too.
enum Callee {
    Function(FunctionId),
    Hook(Hook),
}

impl Checker<'_> {
    fn structure(&mut self, structure: &ast::Struct) -> Result<()> {
        let name = &structure.name;
        check_reserved(name, &["__"])?;
        // `Name(...)` always creates the struct, so it would hide every function with that name, and one of the stage
        // would do that in every sprite.
        let is_built_in = BUILT_IN.contains(&name.text.as_str())
            || [WAIT_UNTIL, SHOW, HIDE].contains(&name.text.as_str())
            || self.functions.iter().any(|function| function.in_library && function.name == name.text)
            || LIST_FUNCTIONS.iter().any(|(function, _)| *function == name.text);
        if is_built_in {
            return fail(
                name.span,
                format!("`{}` is built in, so a struct cannot have that name", name.text),
            );
        }
        if let Some(other) = self.find_struct(&name.text) {
            let mut message = format!("struct `{}` already exists", name.text);
            if other < self.shared_structs {
                message += SHARED_BY_STAGE;
            }
            return fail(name.span, message);
        }
        if self.functions.iter().any(|function| function.from_stage && function.name == name.text) {
            return fail(name.span, format!("there is a function `{}`{SHARED_BY_STAGE}", name.text));
        }
        if self.declared.contains(name.text.as_str()) {
            let message =
                format!("there is a function `{0}`, but `{0}(...)` also has to create the struct", name.text);
            return fail(name.span, message);
        }
        let created = self.created.clone();
        let mut fields: Vec<Field> = Vec::new();
        let mut parts = Vec::new();
        for field in &structure.fields {
            check_reserved(&field.name, &["__"])?;
            if fields.iter().any(|other| other.name == field.name.text) {
                return fail(field.name.span, format!("field `{}` already exists", field.name.text));
            }
            if let ast::TypeName::Struct(ty) = &field.ty
                && ty.text == name.text
            {
                return fail(ty.span, format!("a `{0}` cannot have another `{0}` in it", name.text));
            }
            if let ast::TypeName::Struct(ty) = &field.ty
                && self.find_struct(&ty.text).is_none()
                && self.will_contain(&ty.text, &name.text)
            {
                // Moving one of them above the other would not help.
                let message = format!(
                    "a `{0}` cannot have a `{1}` in it, because a `{1}` has a `{0}` in it",
                    name.text, ty.text
                );
                return fail(ty.span, message);
            }
            let ty = self.resolve(&field.ty)?;
            if field.is_list {
                self.check_items(ty, field.ty.span().unwrap_or(field.name.span))?;
            }
            parts.extend(self.parts(&format!(".{}", field.name.text), ty, field.is_list));
            if parts.len() > MAX_STRUCT_SIZE {
                let message = format!(
                    "this struct is too large: with the structs in it, it can have at most {MAX_STRUCT_SIZE} values"
                );
                return fail(field.name.span, message);
            }
            if let Some(value) = &field.default {
                let mut stored = Vec::new();
                if field.is_list {
                    self.store_list(value, ty, 0, &mut stored)?;
                } else if self.has_lists(ty) {
                    self.store(value, ty, 0, &mut stored)?;
                } else {
                    let checked = self.declared_value(&field.name, ty, value)?;
                    stored.push((0..0, Source::Value(checked)));
                }
                if !stored.iter().all(|(_, source)| source.is_written_out()) {
                    let example = if field.is_list { "`[]` or `[1, 2]`" } else { "0 or \"\"" };
                    return fail(
                        value.span,
                        format!("a field has to start from a written-out value, such as {example}"),
                    );
                }
            }
            let (name, default) = (field.name.text.clone(), field.default.clone());
            fields.push(Field { name, ty, is_list: field.is_list, default });
        }
        // What the defaults create is only needed if something uses this struct.
        self.created = created;
        self.structs.push(Struct { name: name.text.clone(), span: name.span, fields, parts });
        Ok(())
    }

    fn find_struct(&self, name: &str) -> Option<usize> {
        self.structs.iter().position(|structure| structure.name == name)
    }

    /// Whether a struct that is declared further down has `other` in it, directly or in one of its structs.
    fn will_contain(&self, name: &str, other: &str) -> bool {
        let mut waiting = vec![name];
        let mut seen = BTreeSet::new();
        while let Some(name) = waiting.pop() {
            if name == other {
                return true;
            }
            if let Some(structure) = self.declared_structs.get(name)
                && seen.insert(name)
            {
                waiting.extend(structure.fields.iter().filter_map(|field| match &field.ty {
                    ast::TypeName::Struct(ty) => Some(ty.text.as_str()),
                    ast::TypeName::Plain(_) => None,
                }));
            }
        }
        false
    }

    /// The type with this name.
    fn resolve(&self, name: &ast::TypeName) -> Result<Ty> {
        let name = match name {
            ast::TypeName::Plain(ty) => return Ok(Ty::One(*ty)),
            ast::TypeName::Struct(name) => name,
        };
        match self.find_struct(&name.text) {
            Some(index) => Ok(Ty::Struct(index)),
            None if self.declared_structs.contains_key(name.text.as_str()) => {
                fail(name.span, declared_later(&name.text))
            }
            // Without a type behind it, the word itself looks like one.
            None if [Kept::Keep, Kept::Cloud].iter().any(|kept| kept.to_string() == name.text) => fail(
                name.span,
                format!("`{0}` needs `let` or a type after it, as in `{0} num best = 0;`", name.text),
            ),
            None => {
                let message = format!(
                    "there is no type `{}`; the types are `num`, `str`, `bool` and the structs of the script",
                    name.text
                );
                fail(name.span, message)
            }
        }
    }

    fn type_name(&self, ty: Ty) -> String {
        match ty {
            Ty::One(ty) => ty.to_string(),
            Ty::Struct(index) => self.structs[index].name.clone(),
        }
    }

    /// What something with this name and type consists of. If it is a list, `ty` is that of its items.
    fn parts(&self, name: &str, ty: Ty, is_list: bool) -> Vec<Part> {
        match ty {
            Ty::One(ty) => vec![Part { path: name.into(), ty, is_list }],
            Ty::Struct(index) => {
                let parts = self.structs[index].parts.iter();
                parts
                    .map(|part| Part {
                        path: format!("{name}{}", part.path),
                        is_list: is_list || part.is_list,
                        ..*part
                    })
                    .collect()
            }
        }
    }

    /// The types of the single values in this.
    fn types(&self, ty: Ty) -> Vec<Type> {
        match ty {
            Ty::One(ty) => vec![ty],
            Ty::Struct(index) => self.structs[index].parts.iter().map(|part| part.ty).collect(),
        }
    }

    /// Whether this is a struct with a list in it, directly or in one of its structs. These cannot be a value like
    /// others, because there is no Scratch block that gives a whole list.
    fn has_lists(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Struct(index) if self.structs[index].parts.iter().any(|part| part.is_list))
    }

    /// Fails if this cannot be the type of the items of a list.
    fn check_items(&self, ty: Ty, span: Span) -> Result<()> {
        if self.has_lists(ty) {
            let message = format!(
                "the items of a list cannot have lists in them, and a `{}` has one",
                self.type_name(ty)
            );
            return fail(span, message);
        }
        Ok(())
    }

    /// Where a field is among the parts of a struct, and what it is.
    fn field(&self, ty: Ty, field: &ast::Name) -> Result<(Range<usize>, &Field)> {
        let Ty::Struct(index) = ty else {
            let message =
                format!("a {} has no fields, so `.{}` cannot be used on it", self.type_name(ty), field.text);
            return fail(field.span, message);
        };
        let Struct { name, fields, .. } = &self.structs[index];
        let mut start = 0;
        for other in fields {
            let end = start + self.types(other.ty).len();
            if other.name == field.text {
                return Ok((start..end, other));
            }
            start = end;
        }
        let names: Vec<String> = fields.iter().map(|field| format!("`{}`", field.name)).collect();
        fail(field.span, format!("`{name}` has no field `{}`; it has {}", field.text, names.join(" and ")))
    }

    /// The same for the field of a field, and so on, but with the type. Only for paths without a list.
    fn fields(&self, mut ty: Ty, fields: &[ast::Name]) -> Result<(Range<usize>, Ty)> {
        let mut range = 0..self.types(ty).len();
        for field in fields {
            let (inner, field) = self.field(ty, field)?;
            (range, ty) = (range.start + inner.start..range.start + inner.end, field.ty);
        }
        Ok((range, ty))
    }

    /// The list that a path leads to or through, if there is one.
    fn list_at(&self, path: &ast::Path) -> Option<ListAt> {
        if self.find_param(&path.name.text).is_some() {
            return None;
        }
        let Binding { ty, is_list, parts, .. } = self.find_variable(&path.name.text)?;
        if *is_list {
            return Some(ListAt { lists: parts.clone(), ty: *ty, used: 0 });
        }
        let (mut ty, mut start) = (*ty, 0);
        for (index, name) in path.fields.iter().enumerate() {
            let (range, field) = self.field(ty, name).ok()?;
            if field.is_list {
                let lists = parts[start + range.start..start + range.end].to_vec();
                return Some(ListAt { lists, ty: field.ty, used: index + 1 });
            }
            (ty, start) = (field.ty, start + range.start);
        }
        None
    }

    /// How to create this struct, as in `Point(x, y)`.
    fn example(&self, index: usize) -> String {
        let Struct { name, fields, .. } = &self.structs[index];
        let fields: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        format!("{name}({})", fields.join(", "))
    }

    /// A struct as text, written like it is in a script.
    fn struct_text(&self, value: StructValue, ty: Ty, span: Span) -> Result<Expr> {
        if self.has_lists(ty) {
            let message = format!(
                "a `{}` has a list in it, so it cannot be turned into text; use its fields",
                self.type_name(ty)
            );
            return fail(span, message);
        }
        let mut texts = vec![String::new()];
        self.add_texts(ty, &mut texts);
        Ok(Expr::StructText(Box::new(value), texts))
    }

    /// Adds what is around the values of something with this type. The last text goes on.
    fn add_texts(&self, ty: Ty, texts: &mut Vec<String>) {
        let add = |texts: &mut Vec<String>, text: &str| *texts.last_mut().expect("there is one") += text;
        match ty {
            Ty::One(ty) => {
                let quote = if ty == Type::Str { "\"" } else { "" };
                add(texts, quote);
                texts.push(quote.into());
            }
            Ty::Struct(index) => {
                let Struct { name, fields, .. } = &self.structs[index];
                add(texts, &format!("{name}("));
                for (index, field) in fields.iter().enumerate() {
                    add(texts, if index == 0 { "" } else { ", " });
                    self.add_texts(field.ty, texts);
                }
                add(texts, ")");
            }
        }
    }

    fn signature(&self, name: &str, types: &[Taken]) -> String {
        let types: Vec<String> = types
            .iter()
            .map(|taken| {
                let name = self.type_name(taken.ty);
                match taken.kind {
                    TakenKind::Value => name,
                    TakenKind::List => name + "[]",
                    TakenKind::Ref => format!("ref {name}"),
                }
            })
            .collect();
        format!("{name}({})", types.join(", "))
    }

    fn function(&mut self, function: &ast::Function) -> Result<()> {
        let name = &function.name;
        check_reserved(name, &["__"])?;
        if BUILT_IN.contains(&name.text.as_str()) {
            return fail(
                name.span,
                format!("`{}` is built in, so a function cannot have that name", name.text),
            );
        }
        if !self.in_library && self.find_struct(&name.text).is_some() {
            let message = format!("there is a struct `{}`{SHARED_BY_STAGE}", name.text);
            return fail(name.span, message);
        }
        let id = FunctionId(self.functions.len());
        let mut params: Vec<Param> = Vec::new();
        let mut parts = Vec::new();
        let mut types: Vec<Taken> = Vec::new();
        let mut places = Vec::new();
        let outside = self.visible.len();
        for (index, param) in function.params.iter().enumerate() {
            // Scratch keeps arguments in a JavaScript object, which treats this name specially.
            if param.name.text == "__proto__" {
                return fail(param.name.span, "a parameter cannot be called `__proto__`");
            }
            if function.params[..index].iter().any(|other| other.name.text == param.name.text) {
                return fail(param.name.span, format!("parameter `{}` already exists", param.name.text));
            }
            let (name, ty) = (param.name.text.clone(), self.resolve(&param.ty)?);
            if function.stdcall && matches!(ty, Ty::Struct(_)) {
                let message = "a [stdcall] function cannot take a struct; give it the fields one by one";
                return fail(param.name.span, message);
            }
            let kind = match param {
                ast::Param { is_list: true, .. } => TakenKind::List,
                ast::Param { is_ref: true, .. } => TakenKind::Ref,
                _ => TakenKind::Value,
            };
            types.push(Taken { ty, kind });
            if kind != TakenKind::Value {
                let is_list = kind == TakenKind::List;
                if is_list {
                    self.check_items(ty, param.ty.span().unwrap_or(param.name.span))?;
                }
                if function.stdcall {
                    let what = if is_list { "take a list" } else { "change what it is given" };
                    return fail(param.name.span, format!("a [stdcall] function cannot {what}"));
                }
                if is_list
                    && index == 0
                    && LIST_FUNCTIONS.iter().any(|(built_in, _)| *built_in == function.name.text)
                {
                    let message = format!(
                        "`{}` is built in for lists, so a function that takes a list first cannot have that name",
                        function.name.text
                    );
                    return fail(function.name.span, message);
                }
                // The body can use it like any other list or variable.
                let placeholders = self.declare(&name, ty, is_list, Scope::Placeholder(id));
                places.push(Place { parts: placeholders, is_item: false, position: parts.len() });
                continue;
            }
            let start = parts.len();
            if self.has_lists(ty) {
                let type_name = self.type_name(ty);
                let message = if function.stdcall {
                    format!("a [stdcall] function cannot take a `{type_name}`, because it has a list in it")
                } else {
                    format!(
                        "a `{type_name}` has a list in it, which a function cannot get a copy of; take it as \
                         `ref {type_name} {name}`"
                    )
                };
                return fail(param.name.span, message);
            }
            parts.extend(self.parts(&name, ty, false).into_iter().map(|part| (part.path, part.ty)));
            params.push(Param { name, ty, start });
        }
        let returns = match &function.returns {
            None => None,
            Some(ty) => match self.resolve(ty)? {
                Ty::Struct(_) if function.stdcall => {
                    return fail(name.span, "a [stdcall] function cannot return a struct");
                }
                returned if self.has_lists(returned) => {
                    let message = format!(
                        "a function cannot return a `{0}`, because it has a list in it; it can take one with \
                         `ref {0}`, and change that",
                        self.type_name(returned)
                    );
                    return fail(ty.span().unwrap_or(name.span), message);
                }
                ty => Some(ty),
            },
        };
        let signature = self.signature(&name.text, &types);
        // A script can hide functions of the library, so that it keeps working when the library gets new ones. That of a
        // sprite can also hide the ones of the stage.
        let other = self.find_function(&name.text, &types).map(|other| &self.functions[other.0]);
        let origin = (self.in_library, self.from_stage);
        if other.is_some_and(|other| (other.in_library, other.from_stage) == origin) {
            return fail(name.span, format!("function `{signature}` already exists"));
        }

        self.current = Some(Current {
            id,
            name: name.text.clone(),
            params,
            returns,
            is_binding: function.stdcall,
            no_refresh: function.no_refresh,
            calls_itself: false,
            sprite_only: None,
            list: None,
        });
        self.calls.clear();
        self.pauses = false;
        self.needs_refresh = None;
        let names = self.names.len();
        let mut registered = Function {
            name: name.text.clone(),
            signature,
            params: parts,
            types,
            places,
            instance: String::new(),
            returns,
            results: returns.map_or(0, |ty| self.types(ty).len()),
            body: FunctionBody::Block { statements: Vec::new(), calls_itself: false },
            in_library: self.in_library,
            from_stage: self.from_stage,
            first_call: None,
            used: false,
            span: name.span,
            sprite_only: None,
            pauses: false,
            no_refresh: function.no_refresh,
            needs_refresh: None,
            calls: BTreeSet::new(),
        };
        let body = if function.stdcall {
            let hook = self.binding(function)?;
            // Scripts know the function, and not the block behind it.
            self.needs_refresh = self.needs_refresh.take().map(|_| name.text.clone());
            FunctionBody::Binding(hook)
        } else {
            // Registered before its body is checked, so that it can call itself.
            self.functions.push(registered);
            let statements = self.block(&function.body)?;
            registered = self.functions.pop().expect("it was just added");
            if let Some(ty) = returns
                && !always_returns(&statements)
            {
                let ty = self.type_name(ty);
                return fail(
                    name.span,
                    format!("function `{}` can finish without returning a {ty}", name.text),
                );
            }
            let calls_itself = self.current.as_ref().is_some_and(|current| current.calls_itself);
            if let Some(list) = self.current.as_ref().and_then(|current| current.list.as_ref())
                && calls_itself
            {
                let message = format!(
                    "`{}` calls itself, and every call would use the same `{}`; declare the list outside the \
                     function",
                    name.text, list.text
                );
                return fail(list.span, message);
            }
            FunctionBody::Block { statements, calls_itself }
        };
        for name in &mut self.names[names..] {
            (name.function, name.from_stage) = (Some(function.name.span), self.from_stage);
        }
        let mut sprite_only = self.current.take().and_then(|current| current.sprite_only);
        if function.stdcall {
            sprite_only = sprite_only.map(|_| name.text.clone());
        }
        let calls = std::mem::take(&mut self.calls);
        let needs_refresh = self.needs_refresh.take();
        let pauses = self.pauses;
        self.visible.truncate(outside);
        self.functions.push(Function { body, sprite_only, pauses, needs_refresh, calls, ..registered });
        Ok(())
    }

    /// A statement outside every function and `on` block, which has to declare a variable.
    fn top_level(&mut self, statement: &ast::Stmt) -> Result<Vec<(VarId, Initial)>> {
        let ast::StmtKind::Declare { name, value, kept, .. } = &statement.kind else {
            let message = "this has to go inside `on started { }` or another `on` block";
            return fail(statement.span, message);
        };
        // These values are part of the project, and are there before anything runs.
        let checked = self.statement(statement)?;
        if let Some((kept, span)) = kept {
            let Binding { ty, is_list, parts, .. } = self.bindings.last().expect("it was just declared");
            if *kept == Kept::Cloud {
                self.check_cloud(name, *ty, *is_list, *span)?;
            }
            parts.iter().for_each(|id| self.variables[id.0].kept = Some(*kept));
        }
        match checked {
            Stmt::Set(ids, checked, _) if is_written_out(&checked) => {
                Ok(ids.into_iter().zip(single_values(checked).into_iter().map(Initial::Value)).collect())
            }
            Stmt::Store(stored) if stored.iter().all(|stored| stored.value.is_written_out()) => {
                let initial = stored.into_iter().flat_map(|Stored { ids, value }| match value {
                    Source::Value(value) => {
                        ids.into_iter().zip(single_values(value).into_iter().map(Initial::Value)).collect()
                    }
                    Source::Items(items) => initial_lists(ids, items),
                    Source::List(_) => unreachable!("not written out"),
                });
                Ok(initial.collect())
            }
            Stmt::Fill(ids, items) => {
                let ast::ExprKind::List(written) = &value.kind else { unreachable!("only a list fills one") };
                match items.iter().position(|item| !is_written_out(item)) {
                    None => Ok(initial_lists(ids, items)),
                    Some(index) => fail(
                        written[index].span,
                        "the items of a list outside an `on` block have to be written out, such as 0 or \"\"; \
                         add this one in `on started { }`",
                    ),
                }
            }
            _ => fail(
                value.span,
                "a variable outside an `on` block has to start from a written-out value, such as 0 or \"\"; \
                 set it to this in `on started { }`",
            ),
        }
    }

    /// Checks what Scratch needs from a variable on its servers. `span` is the word `cloud`.
    fn check_cloud(&self, name: &ast::Name, ty: Ty, is_list: bool, span: Span) -> Result<()> {
        if !self.is_stage {
            let message = "only the stage can have `cloud` variables; declare it in the script of the stage, where \
                           every sprite can use it";
            return fail(span, message);
        }
        if is_list || ty != Ty::One(Type::Num) {
            let message =
                format!("Scratch only keeps numbers in the cloud, so `{}` has to be a `num`", name.text);
            return fail(name.span, message);
        }
        let count = self.variables.iter().filter(|variable| variable.kept == Some(Kept::Cloud)).count();
        if count >= MAX_CLOUD_VARIABLES {
            let message = format!("a project can only have {MAX_CLOUD_VARIABLES} `cloud` variables");
            return fail(name.span, message);
        }
        Ok(())
    }

    fn event(&mut self, event: &ast::Event, index: usize) -> Result<EventScript> {
        self.event = Some(index);
        let kind = self.event_kind(event)?;
        self.calls.clear();
        let outside = self.visible.len();
        let params = self.event_params(event)?;
        let body = self.block(&event.body)?;
        self.visible.truncate(outside);
        self.event = None;
        Ok(EventScript { event: kind, params, body, calls: std::mem::take(&mut self.calls) })
    }

    /// Declares the values that come with a message, which are variables of the `on` block.
    fn event_params(&mut self, event: &ast::Event) -> Result<Vec<VarId>> {
        let mut ids = Vec::new();
        for ast::Param { name, ty, is_list, is_ref } in &event.params {
            check_reserved(name, &["__", "id_"])?;
            if let Some(other) = self.find_variable(&name.text) {
                let shared = if other.scope == Scope::Stage { SHARED_BY_STAGE } else { "" };
                return fail(name.span, format!("variable `{}` already exists{shared}", name.text));
            }
            let ty = self.resolve(ty)?;
            if *is_ref {
                return fail(name.span, "a message brings a copy of its values, so there is no `ref` here");
            }
            if *is_list || self.has_lists(ty) {
                return fail(name.span, NO_LISTS_IN_MESSAGES);
            }
            let value = self.message_value(ty);
            self.received.last_mut().expect("only this event has values").values.push(value);
            ids.extend(self.declare(&name.text, ty, false, self.scope()));
        }
        Ok(ids)
    }

    fn message_value(&self, ty: Ty) -> MessageValue {
        let parts = self.parts("", ty, false).into_iter().map(|part| (part.path, part.ty));
        MessageValue { ty: self.type_name(ty), parts: parts.collect() }
    }

    fn event_kind(&mut self, event: &ast::Event) -> Result<Event> {
        let ast::Name { text: name, span } = &event.name;
        if let Some(param) = event.params.first()
            && EVENTS.contains(&name.as_str())
            && name != "received"
        {
            let message = format!("`on {name}` does not get any values; only `on received(...)` can");
            return fail(param.name.span, message);
        }
        let example = match name.as_str() {
            "started" | "clicked" | "cloned" => {
                if let Some(arg) = event.args.first() {
                    return fail(arg.span, format!("`on {name}` does not take a value"));
                }
                return Ok(match name.as_str() {
                    "started" => Event::Started,
                    "clicked" => Event::Clicked,
                    _ => {
                        self.need_sprite("on cloned", "on cloned", *span)?;
                        Event::Cloned
                    }
                });
            }
            "key_pressed" => "\"space\"",
            "received" => "\"game over\"",
            "backdrop" => "\"backdrop1\"",
            "timer_above" => "10",
            "loudness_above" => "50",
            _ => {
                let message = format!(
                    "there is no event `{name}`; the events are `started`, `clicked`, `cloned`, \
                     `key_pressed(...)`, `received(...)`, `backdrop(...)`, `timer_above(...)` and \
                     `loudness_above(...)`"
                );
                return fail(*span, message);
            }
        };
        let [arg] = &event.args[..] else {
            return fail(*span, format!("`on {name}` needs one value, as in `on {name}({example})`"));
        };
        if matches!(name.as_str(), "timer_above" | "loudness_above") {
            let ast::ExprKind::Number(number) = arg.kind else {
                return fail(arg.span, format!("this has to be a number, as in `on {name}({example})`"));
            };
            return Ok(match name.as_str() {
                "timer_above" => Event::TimerAbove(number),
                _ => Event::LoudnessAbove(number),
            });
        }
        let ast::ExprKind::Text(text) = &arg.kind else {
            return fail(arg.span, format!("this has to be written out, as in `on {name}({example})`"));
        };
        Ok(match name.as_str() {
            "key_pressed" => {
                check_slot(&Expr::Text(text.clone()), &self.keys(), arg.span)?;
                Event::KeyPressed(text.clone())
            }
            "received" => {
                check_slot(&Expr::Text(text.clone()), &SlotKind::Message, arg.span)?;
                let name = vec![Some(text.clone())];
                self.received.push(MessageUse { name, values: Vec::new(), span: arg.span });
                Event::Received(text.clone())
            }
            _ => {
                let kind = NameKind::BackdropEvent;
                self.names.push(NameUse {
                    kind,
                    name: text.clone(),
                    span: arg.span,
                    function: None,
                    from_stage: false,
                });
                Event::Backdrop(text.clone())
            }
        })
    }

    /// The keys that Scratch knows, which are the ones that the library's `key_pressed` takes.
    fn keys(&self) -> SlotKind {
        let function = self.functions.iter().find(|f| f.in_library && f.name == "key_pressed");
        match function.map(|function| &function.body) {
            Some(FunctionBody::Binding(Hook { slots, .. })) => match &slots[..] {
                [Slot { kind: SlotKind::Menu(_, keys), .. }] => SlotKind::Field(keys.clone()),
                _ => unreachable!("`key_pressed` has one menu"),
            },
            _ => unreachable!("the library has `key_pressed`"),
        }
    }

    /// The structs that are the type of something or that something creates, and the ones in them.
    fn used_structs(&self) -> BTreeSet<usize> {
        let variables = self.bindings.iter().map(|binding| binding.ty);
        let functions = self
            .functions
            .iter()
            .flat_map(|function| function.types.iter().map(|taken| taken.ty).chain(function.returns));
        let mut waiting: Vec<Ty> = variables.chain(functions).collect();
        waiting.extend(self.created.iter().copied().map(Ty::Struct));
        let mut used = BTreeSet::new();
        while let Some(ty) = waiting.pop() {
            if let Ty::Struct(index) = ty
                && used.insert(index)
            {
                waiting.extend(self.structs[index].fields.iter().map(|field| field.ty));
            }
        }
        used
    }

    /// Finds the functions that the script needs.
    fn mark_used(&mut self, events: &[EventScript]) {
        let mut waiting: Vec<usize> = events.iter().flat_map(|event| &event.calls).copied().collect();
        let mut seen = BTreeSet::new();
        while let Some(index) = waiting.pop() {
            if seen.insert(index) {
                self.functions[index].used = true;
                waiting.extend(&self.functions[index].calls);
            }
        }
    }

    /// Notes that the current code uses something that the stage does not have. `cause` is that, which is `name` itself
    /// or something inside it.
    fn need_sprite(&mut self, name: &str, cause: &str, span: Span) -> Result<()> {
        if let Some(function) = &mut self.current {
            // Sprites can use the functions of the stage, so what matters is who calls it.
            function.sprite_only.get_or_insert_with(|| cause.into());
        } else if self.is_stage {
            let subject =
                if name == cause { format!("`{name}`") } else { format!("`{name}` uses `{cause}`, which") };
            return fail(span, format!("{subject} only works in the script of a sprite, not of the stage"));
        }
        Ok(())
    }

    /// Notes that the current code uses something that freezes the project without screen refresh. `cause` is what
    /// makes it do that, which is `name` itself or something inside it.
    fn need_refresh(&mut self, name: &str, cause: &str, span: Span) -> Result<()> {
        if self.current.as_ref().is_some_and(|function| function.no_refresh) {
            let subject =
                if name == cause { format!("`{name}`") } else { format!("`{name}` uses `{cause}`, which") };
            let message = format!(
                "{subject} cannot be used in a [no_refresh] function, because the whole project would freeze while \
                 it waits"
            );
            return fail(span, message);
        }
        self.needs_refresh.get_or_insert_with(|| cause.into());
        Ok(())
    }

    /// The body of a `[stdcall]` function, which is always a single hook.
    fn binding(&mut self, function: &ast::Function) -> Result<Hook> {
        use ast::{ExprKind, StmtKind};
        let returns = function.returns.is_some();
        let expected = if returns { HOOK_RETURN } else { HOOK_VOID };
        if let [statement] = &function.body[..] {
            let call = match &statement.kind {
                StmtKind::Call(call) if !returns => Some(call),
                StmtKind::Return(Some(ast::Expr { kind: ExprKind::Call(call), .. })) if returns => Some(call),
                _ => None,
            };
            if let Some(call) = call.filter(|call| call.name.text == expected) {
                return self.hook(call);
            }
        }
        let statement = if returns { format!("return {expected}") } else { expected.into() };
        fail(
            function.name.span,
            format!(
                "`{}` is a [stdcall] function, so its body must be a single `{statement}(...);` (remove \
                 `[stdcall]` to make it a normal function)",
                function.name.text
            ),
        )
    }

    /// The statements of a block. Variables declared in it stop existing at its end.
    fn block(&mut self, statements: &[ast::Stmt]) -> Result<Vec<Stmt>> {
        let outside = self.visible.len();
        let checked = statements.iter().map(|statement| self.statement(statement)).collect();
        self.visible.truncate(outside);
        checked
    }

    fn statement(&mut self, statement: &ast::Stmt) -> Result<Stmt> {
        use ast::StmtKind;
        if let StmtKind::Call(call) = &statement.kind
            && self.find_struct(&call.name.text).is_none()
        {
            self.check_labels(call)?;
        }
        Ok(match &statement.kind {
            StmtKind::Declare { name, ty, is_list, value, kept } => {
                if let Some((kept, span)) = kept
                    && self.scope() != Scope::TopLevel
                {
                    let message = format!(
                        "`{kept}` only works outside every `{{ }}`; a variable in here is new each time this runs"
                    );
                    return fail(*span, message);
                }
                check_reserved(name, &["__", "id_"])?;
                if self.find_param(&name.text).is_some() {
                    return fail(name.span, format!("variable `{}` already exists", name.text));
                }
                let scope = self.scope();
                let is_taken = |other: &Scope| *other == scope || matches!(other, Scope::Placeholder(_));
                // A function can hide variables from outside it, so that it does not have to know about them.
                let other = self.find_variable(&name.text).map(|binding| binding.scope);
                if let Some(other) = other.filter(|other| self.current.is_none() || is_taken(other)) {
                    let mut message = format!("variable `{}` already exists", name.text);
                    if other == Scope::Stage {
                        message += SHARED_BY_STAGE;
                    }
                    return fail(name.span, message);
                }
                let ty = ty.as_ref().map(|ty| self.resolve(ty)).transpose()?;
                // Checked before the name exists, so that a variable cannot be used in its own declaration.
                if let ast::ExprKind::List(items) = &value.kind {
                    let (items, ty) = self.list(name, ty, *is_list, items, value.span)?;
                    if let Some(function) = &mut self.current {
                        function.list.get_or_insert_with(|| name.clone());
                    }
                    return Ok(Stmt::Fill(self.declare(&name.text, ty, true, scope), items));
                }
                if let Some(ty) = ty.filter(|_| *is_list) {
                    self.check_items(ty, name.span)?;
                    let message =
                        "expected a list, such as `[]` or `[1, 2]`; to copy a list, add its items one by one";
                    return fail(value.span, message);
                }
                let created = match &value.kind {
                    ast::ExprKind::Call(call) => self.find_struct(&call.name.text).map(Ty::Struct),
                    _ => None,
                };
                let (value, ty) = match ty.or(created.filter(|ty| self.has_lists(*ty))) {
                    Some(ty) if self.has_lists(ty) => {
                        let mut stored = Vec::new();
                        self.store(value, ty, 0, &mut stored)?;
                        return Ok(self.declare_with_lists(name, ty, scope, stored));
                    }
                    Some(ty) => (self.declared_value(name, ty, value)?, ty),
                    None => match self.value(value)? {
                        (Operand::Struct(StructValue::Variables(ids)), ty) if self.has_lists(ty) => {
                            let mut stored = Vec::new();
                            self.copy(&ids, ty, 0, &mut stored);
                            return Ok(self.declare_with_lists(name, ty, scope, stored));
                        }
                        other => other,
                    },
                };
                Stmt::Set(self.declare(&name.text, ty, false, scope), value, None)
            }
            StmtKind::Assign { place: ast::Place { path, index: Some(index), fields }, op, value } => {
                self.assign_item(path, index, fields, *op, value)?
            }
            StmtKind::Assign { place: ast::Place { path, index: None, .. }, op, value } => {
                let ast::Path { name, fields } = path;
                if self.find_param(&name.text).is_some() {
                    let ty = self.find_param(&name.text).map(|param| self.type_name(param.ty));
                    let hint = format!(
                        "to change what the function is given, take it as `ref {} {}`",
                        ty.unwrap_or_default(),
                        name.text
                    );
                    let mut message = format!("cannot assign to parameter `{}`; {hint}", name.text);
                    if !fields.is_empty() {
                        message += &format!(", and to change a copy, start with `let copy = {};`", name.text);
                    }
                    return fail(name.span, message);
                }
                if let Some(ListAt { used, .. }) = self.list_at(path) {
                    let message = format!(
                        "`{0}` is a list; change one item with `{0}[0]{1} = ...`, or use `clear({0})` and `add({0}, ...)`",
                        path.text(used),
                        ast::fields_text(&fields[used..])
                    );
                    return fail(name.span, message);
                }
                let Some(binding) = self.find_variable(&name.text) else {
                    return fail(name.span, self.missing_variable(&name.text));
                };
                let (range, ty) = self.fields(binding.ty, fields)?;
                let variables = binding.parts[range].to_vec();
                let changed = fields.last().map(|field| name.span.to(field.span));
                let Some(op) = op else {
                    if self.has_lists(ty) {
                        let mut stored = Vec::new();
                        self.store(value, ty, 0, &mut stored)?;
                        return Ok(store_in(&variables, stored));
                    }
                    return Ok(Stmt::Set(variables, self.expect_any(value, ty)?, changed));
                };
                let (variable, shown) = (variables[0], path.text(fields.len()));
                if (op, ty) == (&BinaryOp::Add, Ty::One(Type::Str)) {
                    let added = self.added_text(value, &shown)?;
                    let current = Box::new(Expr::Variable(variable));
                    let joined = Expr::Join(current, Box::new(added));
                    return Ok(Stmt::Set(variables, Operand::One(joined), changed));
                }
                self.check_changes_number(ty, name.span, &shown)?;
                match (op, self.expect(value, Type::Num)?) {
                    (BinaryOp::Add, value) => Stmt::Change(variable, value, changed),
                    (BinaryOp::Subtract, Expr::Number(number)) => {
                        Stmt::Change(variable, Expr::Number(0.0 - number), changed)
                    }
                    (op, value) => {
                        let current = Box::new(Expr::Variable(variable));
                        Stmt::Set(
                            variables,
                            Operand::One(Expr::Binary(*op, current, Box::new(value))),
                            changed,
                        )
                    }
                }
            }
            StmtKind::Call(call) if self.is_list_call(call) => self.list_command(call)?,
            StmtKind::Call(call) if self.is_wait(call) => {
                let [condition] = &call.args[..] else {
                    let message = format!("`{WAIT_UNTIL}` needs exactly one condition");
                    return fail(call.name.span, message);
                };
                self.pauses = true;
                self.need_refresh(WAIT_UNTIL, WAIT_UNTIL, call.name.span)?;
                Stmt::WaitUntil(self.expect(condition, Type::Bool)?)
            }
            StmtKind::Call(call) if self.is_show(call) => self.show(call)?,
            StmtKind::Call(call) if self.is_send(call) => self.send(call)?,
            StmtKind::Call(call)
                if self.find_struct(&call.name.text).is_some() || self.built_in(call)?.is_some() =>
            {
                return fail(call.name.span, format!("the value of `{}` is not used", call.name.text));
            }
            StmtKind::Call(call) => match self.call(call)? {
                (Callee::Function(id), args, places) => {
                    let function = &self.functions[id.0];
                    let only_gives_value =
                        matches!(function.body, FunctionBody::Binding(_)) || function.is_text_search();
                    if function.returns.is_some() && only_gives_value {
                        return fail(
                            call.name.span,
                            format!("the value of `{}` is not used", call.name.text),
                        );
                    }
                    Stmt::Call(Call { function: id, args, places, span: call.name.span })
                }
                (Callee::Hook(_), ..) if call.name.text != HOOK_VOID => {
                    return fail(call.name.span, format!("the value of `{}` is not used", call.name.text));
                }
                (Callee::Hook(hook), ..) => Stmt::Hook(hook),
            },
            StmtKind::Break => Stmt::Break,
            StmtKind::Continue => Stmt::Continue,
            StmtKind::Return(value) => Stmt::Return(self.return_value(value.as_ref(), statement.span)?),
            StmtKind::If { condition, body, otherwise } => {
                Stmt::If(self.expect(condition, Type::Bool)?, self.block(body)?, self.block(otherwise)?)
            }
            StmtKind::While { condition, body } => {
                self.pauses = true;
                Stmt::While(self.expect(condition, Type::Bool)?, self.block(body)?)
            }
            StmtKind::For { start, condition, step, body } => {
                self.pauses = true;
                // The variable is there for the whole loop, but not after it.
                let outside = self.visible.len();
                let start = Box::new(self.statement(start)?);
                let checked = Stmt::For {
                    start,
                    is_own: self.visible.len() > outside,
                    condition: self.expect(condition, Type::Bool)?,
                    step: Box::new(self.statement(step)?),
                    body: self.block(body)?,
                };
                self.visible.truncate(outside);
                checked
            }
        })
    }

    /// `list[index] = value`, or with an operator. `fields` are the names behind the `]`.
    fn assign_item(
        &mut self,
        list: &ast::Path,
        index: &ast::Expr,
        fields: &[ast::Name],
        op: Option<BinaryOp>,
        value: &ast::Expr,
    ) -> Result<Stmt> {
        let (lists, ty) = self.list_variable(list)?;
        let (range, ty) = self.fields(ty, fields)?;
        let lists = lists[range].to_vec();
        let Some(op) = op else {
            let index = self.list_index(list, index)?;
            return Ok(Stmt::Replace(lists, index, self.expect_any(value, ty)?));
        };
        let item = format!("{}[...]{}", list.text(list.fields.len()), ast::fields_text(fields));
        let adds_text = (op, ty) == (BinaryOp::Add, Ty::One(Type::Str));
        if !adds_text {
            self.check_changes_number(ty, list.span(), &item)?;
        }
        let index = self.list_index(list, index)?;
        let value = if adds_text { self.added_text(value, &item)? } else { self.expect(value, Type::Num)? };
        Ok(Stmt::Update(lists[0], index, op, value))
    }

    /// Fails if a variable or item that is changed with `-=` or the like does not hold a number.
    fn check_changes_number(&self, ty: Ty, span: Span, name: &str) -> Result<()> {
        if ty == Ty::One(Type::Num) {
            return Ok(());
        }
        let ty = self.type_name(ty);
        fail(span, format!("only a num can be changed like this, but `{name}` is a {ty}"))
    }

    fn return_value(&mut self, value: Option<&ast::Expr>, statement: Span) -> Result<Option<Operand>> {
        let Some(function) = &self.current else {
            return match value {
                Some(value) => fail(value.span, "cannot return a value outside a function"),
                None => Ok(None),
            };
        };
        match (value, function.returns) {
            (None, None) => Ok(None),
            (None, Some(ty)) => {
                fail(statement, format!("`{}` must return a {}", function.name, self.type_name(ty)))
            }
            (Some(value), None) => fail(value.span, format!("`{}` does not return a value", function.name)),
            (Some(value), Some(ty)) => self.expect_any(value, ty).map(Some),
        }
    }

    /// The items of a new list, and their type.
    fn list(
        &mut self,
        name: &ast::Name,
        ty: Option<Ty>,
        is_list: bool,
        items: &[ast::Expr],
        span: Span,
    ) -> Result<(Vec<Operand>, Ty)> {
        if let Some(ty) = ty.filter(|_| !is_list) {
            let ty = self.type_name(ty);
            return fail(
                span,
                format!("expected {ty}, found a list; write `{ty}[] {}` to store it", name.text),
            );
        }
        let mut checked = Vec::new();
        let mut ty = ty;
        for item in items {
            let (value, found) = self.value(item)?;
            let expected = *ty.get_or_insert(found);
            let is_struct = [found, expected].iter().any(|ty| matches!(ty, Ty::Struct(_)));
            if found != expected && (is_struct || is_written_out(&value)) {
                let (expected, found) = (self.type_name(expected), self.type_name(found));
                return fail(
                    item.span,
                    format!("expected {expected}, found {found}; all items need the same type"),
                );
            }
            checked.push(match (value, found, expected) {
                (Operand::One(value), Ty::One(found), Ty::One(expected)) => {
                    Operand::One(Self::has_type(item, (value, found), expected)?)
                }
                (value, ..) => value,
            });
        }
        match ty {
            Some(ty) => {
                self.check_items(ty, items.first().map_or(name.span, |item| item.span))?;
                Ok((checked, ty))
            }
            None => fail(
                span,
                format!(
                    "write down what an empty list is for, as in `num[] {0} = [];` or `str[] {0} = [];`",
                    name.text
                ),
            ),
        }
    }

    /// The Scratch lists for the list at this path, and the type of its items.
    fn list_variable(&self, path: &ast::Path) -> Result<(Vec<VarId>, Ty)> {
        if let Some(ListAt { lists, ty, used }) = self.list_at(path) {
            if used < path.fields.len() {
                let message = format!(
                    "`{0}` is a list, so the number of the item comes first, as in `{0}[0]{1}`",
                    path.text(used),
                    ast::fields_text(&path.fields[used..])
                );
                return fail(path.span(), message);
            }
            return Ok((lists, ty));
        }
        let name = &path.name;
        let param = self.find_param(&name.text).map(|param| param.ty);
        let Some(ty) = param.or_else(|| self.find_variable(&name.text).map(|binding| binding.ty)) else {
            return fail(name.span, self.missing_variable(&name.text));
        };
        let (_, ty) = self.fields(ty, &path.fields)?;
        let hint =
            if ty == Ty::One(Type::Str) { "; use `letter_of(1, ...)` to get a letter of a text" } else { "" };
        fail(path.span(), format!("`{}` is not a list{hint}", path.text(path.fields.len())))
    }

    fn list_index(&mut self, list: &ast::Path, index: &ast::Expr) -> Result<Expr> {
        let checked = self.expect(index, Type::Num)?;
        if matches!(checked, Expr::Number(number) if number < 0.0) {
            let message = format!(
                "the first item is number 0, and the last one is `{0}[length({0}) - 1]`",
                list.text(list.fields.len())
            );
            return fail(index.span, message);
        }
        Ok(checked)
    }

    /// Whether the script or the stage has a function with this name, which is then used instead of a built-in one that
    /// is not in the library.
    fn is_replaced(&self, name: &str) -> bool {
        // The functions of the stage do not know the ones that a sprite declares.
        self.functions.iter().any(|function| !function.in_library && function.name == name)
            || !self.from_stage && self.declared.contains(name)
    }

    /// Whether this sends a message with values.
    fn is_send(&self, call: &ast::Call) -> bool {
        let name = call.name.text.as_str();
        call.args.len() > 1 && SEND_FUNCTIONS.contains(&name) && !self.is_replaced(name)
    }

    fn send(&mut self, call: &ast::Call) -> Result<Stmt> {
        let [name, values @ ..] = &call.args[..] else { unreachable!("it has values") };
        let ast::ExprKind::Text(message) = &name.kind else {
            let message = format!(
                "the name of a message with values must be written out, as in `{}(\"damage\", 5)`",
                call.name.text
            );
            return fail(name.span, message);
        };
        let without = ast::Call {
            args: vec![name.clone()],
            labels: vec![None],
            is_method: false,
            name: call.name.clone(),
        };
        let (Callee::Function(function), args, places) = self.call(&without)? else {
            unreachable!("it is in the library")
        };
        let sent = self.sent.len() - 1;
        let mut checked = Vec::new();
        for value in values {
            let is_list = matches!(value.kind, ast::ExprKind::List(_))
                || value.path().is_some_and(|path| {
                    self.list_at(&path).is_some_and(|list| list.used == path.fields.len())
                });
            if is_list {
                return fail(value.span, NO_LISTS_IN_MESSAGES);
            }
            let (operand, ty) = self.value(value)?;
            if self.has_lists(ty) {
                return fail(value.span, NO_LISTS_IN_MESSAGES);
            }
            let ty = self.message_value(ty);
            self.sent[sent].values.push(ty);
            checked.push(operand);
        }
        let call = Call { function, args, places, span: call.name.span };
        Ok(Stmt::Send { message: message.clone(), values: checked, call })
    }

    fn is_wait(&self, call: &ast::Call) -> bool {
        call.name.text == WAIT_UNTIL && !self.is_replaced(WAIT_UNTIL)
    }

    /// Whether this is `show` or `hide`.
    fn is_show(&self, call: &ast::Call) -> bool {
        let name = call.name.text.as_str();
        [SHOW, HIDE].contains(&name) && !self.is_replaced(name)
    }

    /// `show(...)` or `hide(...)`. A struct has a display for each value in it.
    fn show(&self, call: &ast::Call) -> Result<Stmt> {
        let name = &call.name.text;
        let [arg] = &call.args[..] else {
            let mut message = format!("`{name}` needs exactly one variable or list, as in `{name}(score)`");
            if call.args.is_empty() {
                message += &format!("; for the sprite itself, use `{name}_sprite()`");
            }
            return fail(call.name.span, message);
        };
        let Some(path) = arg.path() else {
            let message = format!(
                "`{name}` needs the name of a variable or list, as in `{name}(score)`, and not a value or an item"
            );
            return fail(arg.span, message);
        };
        let variable = &path.name;
        let binding = self.find_variable(&variable.text);
        let scope = binding.map(|binding| binding.scope);
        if self.find_param(&variable.text).is_some() || matches!(scope, Some(Scope::Placeholder(_))) {
            let message = format!(
                "`{}` is a parameter, which only exists in this function; `{name}` needs the variable or list itself",
                variable.text
            );
            return fail(variable.span, message);
        }
        let Some(binding) = binding else {
            return fail(variable.span, self.missing_variable(&variable.text));
        };
        if !matches!(binding.scope, Scope::Stage | Scope::TopLevel) {
            let message = format!(
                "`{}` only exists inside the `{{ }}` that declares it, so it cannot stay on the stage; declare it \
                 outside every `{{ }}`",
                variable.text
            );
            return fail(variable.span, message);
        }
        let (parts, ty, used) = match self.list_at(&path) {
            Some(ListAt { lists, ty, used }) => (lists, ty, used),
            None => (binding.parts.clone(), binding.ty, 0),
        };
        let (range, _) = self.fields(ty, &path.fields[used..])?;
        Ok(Stmt::Show(parts[range].to_vec(), name == SHOW))
    }

    /// Whether this is one of the functions for lists. They only count as that if they are given one, so scripts can
    /// have their own functions with these names.
    fn is_list_call(&self, call: &ast::Call) -> bool {
        let is_list = |arg: &ast::Expr| arg.path().is_some_and(|path| self.list_at(&path).is_some());
        LIST_FUNCTIONS.iter().any(|(name, _)| *name == call.name.text)
            && call.args.first().is_some_and(is_list)
    }

    /// The list that a call is about, the type of its items, and the other arguments. If it is about a field of the
    /// items, these are the Scratch lists for that field, and its type.
    fn list_call<'c>(&self, call: &'c ast::Call) -> Result<(ast::Path, Vec<VarId>, Ty, &'c [ast::Expr])> {
        let (first, args) = call.args.split_first().expect("`is_list_call` found a list");
        let mut list = first.path().expect("`is_list_call` found a list");
        let ListAt { lists, ty, used } = self.list_at(&list).expect("`is_list_call` found a list");
        let fields = list.fields.split_off(used);
        let (range, ty) = self.fields(ty, &fields)?;
        let lists = lists[range].to_vec();
        if !fields.is_empty() && !FIELD_FUNCTIONS.contains(&call.name.text.as_str()) {
            let message = format!(
                "`{0}` needs the whole list `{1}`, and not a field of its items; only `contains` and `index_of` can \
                 take one",
                call.name.text,
                list.text(used)
            );
            return fail(first.span, message);
        }
        let (_, params) = LIST_FUNCTIONS.iter().find(|(name, _)| *name == call.name.text).expect("checked");
        if args.len() != params.len() {
            let params: String = params.iter().map(|param| format!(", {param}")).collect();
            let path = list.text(used) + &ast::fields_text(&fields);
            let message = format!("write this as `{}({path}{params})`", call.name.text);
            return fail(call.name.span, message);
        }
        Ok((list, lists, ty, args))
    }

    /// A call that changes a list.
    fn list_command(&mut self, call: &ast::Call) -> Result<Stmt> {
        let (list, lists, ty, args) = self.list_call(call)?;
        Ok(match (call.name.text.as_str(), args) {
            ("add", [value]) => Stmt::Add(lists, self.expect_any(value, ty)?),
            ("insert", [index, value]) => {
                Stmt::Insert(lists, self.list_index(&list, index)?, self.expect_any(value, ty)?)
            }
            ("remove", [index]) => Stmt::Remove(lists, self.list_index(&list, index)?),
            ("clear", []) => Stmt::Fill(lists, Vec::new()),
            _ => return fail(call.name.span, format!("the value of `{}` is not used", call.name.text)),
        })
    }

    /// A call that finds something out about a list.
    fn list_value(&mut self, call: &ast::Call) -> Result<(Expr, Type)> {
        let (_, lists, ty, args) = self.list_call(call)?;
        Ok(match (call.name.text.as_str(), args) {
            ("length", []) => (Expr::Length(lists[0]), Type::Num),
            (name @ ("contains" | "index_of"), [value]) => {
                let value = self.expect_any(value, ty)?;
                let is_exact = match (&value, &self.types(ty)[..]) {
                    (Operand::One(value), [Type::Str]) => may_be_number(value) || !has_no_case(value),
                    (_, [ty]) => *ty == Type::Str,
                    _ => true,
                };
                let search = if is_exact {
                    // This takes a loop.
                    self.pauses = true;
                    Search::Exact
                } else {
                    Search::Scratch
                };
                match name {
                    "contains" => (Expr::Contains(lists, Box::new(value), search), Type::Bool),
                    _ => (Expr::IndexOf(lists, Box::new(value), search), Type::Num),
                }
            }
            _ => return fail(call.name.span, format!("`{}` does not return a value", call.name.text)),
        })
    }

    /// The value of a variable whose type is written out.
    fn declared_value(&mut self, name: &ast::Name, ty: Ty, value: &ast::Expr) -> Result<Operand> {
        use ast::ExprKind::{Bool, Number, Text};
        if let Ty::One(ty) = ty
            && matches!(value.kind, Number(_) | Text(_) | Bool(_))
        {
            let (checked, found) = self.expr(value)?;
            if found != ty {
                let message = format!("expected {ty}, found {found}; write `let {}` to store it", name.text);
                return fail(value.span, message);
            }
            return Ok(Operand::One(checked));
        }
        self.expect_any(value, ty)
    }

    /// A value of any type, which has to be `expected`.
    fn expect_any(&mut self, expr: &ast::Expr, expected: Ty) -> Result<Operand> {
        let index = match expected {
            Ty::One(ty) => return self.expect(expr, ty).map(Operand::One),
            Ty::Struct(index) => index,
        };
        let (checked, found) = self.value(expr)?;
        if found == expected { Ok(checked) } else { self.wrong_struct(expr, index, found) }
    }

    /// The error for a value of another type where this struct is needed.
    fn wrong_struct<T>(&self, expr: &ast::Expr, index: usize, found: Ty) -> Result<T> {
        let expected = Ty::Struct(index);
        let mut message = format!("expected {}, found {}", self.type_name(expected), self.type_name(found));
        if matches!(found, Ty::One(_)) {
            message += &format!("; create one, as in `{}`", self.example(index));
        }
        fail(expr.span, message)
    }

    fn expect(&mut self, expr: &ast::Expr, expected: Type) -> Result<Expr> {
        match self.value(expr)? {
            (Operand::One(checked), Ty::One(ty)) => Self::has_type(expr, (checked, ty), expected),
            (_, ty) => {
                let (found, hint) = (self.type_name(ty), self.field_hint(expr, ty, Some(expected)));
                fail(expr.span, format!("expected {expected}, found {found}{hint}"))
            }
        }
    }

    /// How to use a struct where only a single value works, to go at the end of an error message. Without `expected`,
    /// every type works.
    fn field_hint(&self, expr: &ast::Expr, ty: Ty, expected: Option<Type>) -> String {
        let Ty::Struct(index) = ty else { return String::new() };
        // These are never structs themselves.
        let mut parts = self.structs[index].parts.iter().filter(|part| !part.is_list);
        let Some(first) = parts.clone().next() else { return String::new() };
        let fitting = parts.find(|part| expected.is_none_or(|expected| part.ty == expected));
        let path = &fitting.unwrap_or(first).path;
        if expected == Some(Type::Str) && fitting.is_none() {
            return "; use `str(...)` to turn it into text".into();
        }
        let conversion = match expected {
            Some(expected) if fitting.is_none() => match expected {
                Type::Num => ", with `num(...)` around it",
                Type::Str => unreachable!("handled above"),
                Type::Bool => ", in a comparison",
            },
            _ => "",
        };
        match &expr.kind {
            ast::ExprKind::Variable(name) => {
                format!("; use one of its fields, as in `{name}{path}`{conversion}")
            }
            _ => format!("; use one of its fields, such as `{}`{conversion}", path.trim_start_matches('.')),
        }
    }

    /// A value of any type that is not a struct.
    fn expr(&mut self, expr: &ast::Expr) -> Result<(Expr, Type)> {
        let value = self.value(expr)?;
        self.single(expr, value, None)
    }

    /// `value` is what `expr` turned into, which must not be a struct. `expected` is for the error message.
    fn single(&self, expr: &ast::Expr, value: (Operand, Ty), expected: Option<Type>) -> Result<(Expr, Type)> {
        match value {
            (Operand::One(checked), Ty::One(ty)) => Ok((checked, ty)),
            (_, ty) => {
                let (name, hint) = (self.type_name(ty), self.field_hint(expr, ty, expected));
                fail(expr.span, format!("a {name} is a struct, which cannot be used here{hint}"))
            }
        }
    }

    /// `checked` is what `expr` turned into, with its type.
    fn has_type(expr: &ast::Expr, (checked, ty): (Expr, Type), expected: Type) -> Result<Expr> {
        if ty != expected && !is_raw_block(expr) {
            let hint = if matches!(checked, Expr::Text(_)) { "" } else { conversion_hint(expected, ty) };
            return fail(expr.span, format!("expected {expected}, found {ty}{hint}"));
        }
        Ok(checked)
    }

    fn value(&mut self, expr: &ast::Expr) -> Result<(Operand, Ty)> {
        use ast::ExprKind;
        let (value, ty) = match &expr.kind {
            ExprKind::Number(value) => (Expr::Number(*value), Type::Num),
            ExprKind::Text(value) => (Expr::Text(value.clone()), Type::Str),
            ExprKind::Bool(value) => (Expr::Bool(*value), Type::Bool),
            ExprKind::Variable(name) => return self.named_value(name, expr.span),
            ExprKind::Field { object, field } => {
                let (value, ty) = self.value(object)?;
                let (range, field) = self.field(ty, field)?;
                if field.is_list {
                    let list = expr.path().map_or(field.name.clone(), |path| path.text(path.fields.len()));
                    return fail(expr.span, not_a_value(&list));
                }
                let ty = field.ty;
                let Operand::Struct(value) = value else { unreachable!("only structs have fields") };
                return Ok((part(value, range, ty), ty));
            }
            ExprKind::List(_) => {
                let message = "a list can only be written where it gets its name, as in `let scores = [1, 2];`, or for a field \
                     that is a list";
                return fail(expr.span, message);
            }
            ExprKind::Item { list, index } => {
                let (lists, ty) = self.list_variable(list)?;
                let index = Box::new(self.list_index(list, index)?);
                let value = match ty {
                    Ty::One(_) => Operand::One(Expr::Item(lists[0], index)),
                    Ty::Struct(_) => Operand::Struct(StructValue::Item(lists, index)),
                };
                return Ok((value, ty));
            }
            ExprKind::Call(call) => {
                if let Some(index) = self.find_struct(&call.name.text) {
                    if self.has_lists(Ty::Struct(index)) {
                        let message = format!(
                            "a `{0}` has a list in it, so it has to be in a variable before anything can use it, \
                             as in `let x = {1};`",
                            call.name.text,
                            self.example(index)
                        );
                        return fail(call.name.span, message);
                    }
                    return Ok((self.new_struct(call, index)?, Ty::Struct(index)));
                }
                self.check_labels(call)?;
                if self.is_list_call(call) {
                    let (value, ty) = self.list_value(call)?;
                    return Ok((Operand::One(value), Ty::One(ty)));
                }
                if let Some((value, ty)) = self.built_in(call)? {
                    return Ok((Operand::One(value), Ty::One(ty)));
                }
                let (callee, args, places) = self.call(call)?;
                let returns = match &callee {
                    Callee::Function(id) => self.functions[id.0].returns,
                    Callee::Hook(_) => match call.name.text.as_str() {
                        HOOK_VOID => None,
                        HOOK_RETURN => Some(Ty::One(Type::Num)),
                        // `contains`, if it only takes one block.
                        _ => Some(Ty::One(Type::Bool)),
                    },
                };
                let Some(returns) = returns else {
                    return fail(expr.span, format!("`{}` does not return a value", call.name.text));
                };
                let id = match callee {
                    Callee::Function(id) => id,
                    Callee::Hook(hook) => return Ok((Operand::One(Expr::Hook(hook)), returns)),
                };
                let call = Call { function: id, args, places, span: call.name.span };
                let value = match returns {
                    Ty::One(_) => Operand::One(Expr::Call(call)),
                    Ty::Struct(_) => Operand::Struct(StructValue::Call(call)),
                };
                return Ok((value, returns));
            }
            ExprKind::Negate(operand) => {
                (Expr::Negate(Box::new(self.expect(operand, Type::Num)?)), Type::Num)
            }
            ExprKind::Not(operand) => (Expr::Not(Box::new(self.expect(operand, Type::Bool)?)), Type::Bool),
            ExprKind::Binary { op, left, right } => {
                if matches!(op, BinaryOp::Equal | BinaryOp::NotEqual) {
                    (self.equality(*op, left, right)?, Type::Bool)
                } else if *op == BinaryOp::Add {
                    self.sum(left, right)?
                } else {
                    let (left, right, result) = self.operands(*op, left, right, expr.span)?;
                    (Expr::Binary(*op, Box::new(left), Box::new(right)), result)
                }
            }
        };
        Ok((Operand::One(value), Ty::One(ty)))
    }

    /// The value of a parameter or variable.
    fn named_value(&self, name: &str, span: Span) -> Result<(Operand, Ty)> {
        if let Some(&Param { ty, start, .. }) = self.find_param(name) {
            let value = match ty {
                Ty::One(_) => Operand::One(Expr::Param(start)),
                Ty::Struct(_) => Operand::Struct(StructValue::Params(start..start + self.types(ty).len())),
            };
            return Ok((value, ty));
        }
        let Some(binding) = self.find_variable(name) else {
            return fail(span, self.missing_variable(name));
        };
        if binding.is_list {
            return fail(span, not_a_value(name));
        }
        let value = match binding.ty {
            Ty::One(_) => Operand::One(Expr::Variable(binding.parts[0])),
            Ty::Struct(_) => Operand::Struct(StructValue::Variables(binding.parts.clone())),
        };
        Ok((value, binding.ty))
    }

    /// `Name(...)`, with a value for each field that needs one. Values with the name of a field in front come last.
    fn new_struct(&mut self, call: &ast::Call, index: usize) -> Result<Operand> {
        let mut values: Vec<Option<Operand>> = self.structs[index].fields.iter().map(|_| None).collect();
        let mut order = Vec::new();
        for (field, value) in self.new_fields(call, index)? {
            values[field] = Some(self.expect_any(&value, self.structs[index].fields[field].ty)?);
            order.push(field);
        }
        let values = values.into_iter().map(|value| value.expect("each field has a value"));
        Ok(Operand::Struct(StructValue::New(values.collect(), order)))
    }

    /// The position of each field of a new struct and its value, in the order in which they are worked out.
    fn new_fields<'c>(
        &mut self,
        call: &'c ast::Call,
        index: usize,
    ) -> Result<Vec<(usize, Cow<'c, ast::Expr>)>> {
        self.created.insert(index);
        let Struct { name, fields, .. } = &self.structs[index];
        if call.is_method {
            let message = format!("`{name}` is a struct, which is created with `{}`", self.example(index));
            return fail(call.name.span, message);
        }
        let is_plain =
            call.labels.iter().all(Option::is_none) && fields.iter().all(|field| field.default.is_none());
        if call.args.len() > fields.len() || is_plain && call.args.len() < fields.len() {
            let example = self.example(index);
            return fail(call.name.span, format!("`{name}` needs a value for each field, as in `{example}`"));
        }
        let mut values: Vec<(usize, Cow<ast::Expr>)> = Vec::new();
        for (position, (value, label)) in call.args.iter().zip(&call.labels).enumerate() {
            let field = match label {
                None if call.labels[..position].iter().any(Option::is_some) => {
                    let message =
                        "this value needs the name of its field too, because one before it has a name";
                    return fail(value.span, message);
                }
                None => position,
                Some(label) => {
                    // For the error if there is none.
                    self.field(Ty::Struct(index), label)?;
                    fields.iter().position(|field| field.name == label.text).expect("it was just found")
                }
            };
            if let Some(label) = label
                && values.iter().any(|(other, _)| *other == field)
            {
                return fail(label.span, format!("`{}` already has a value", label.text));
            }
            values.push((field, Cow::Borrowed(value)));
        }
        for (position, field) in fields.iter().enumerate() {
            if values.iter().any(|(other, _)| *other == position) {
                continue;
            }
            let Some(default) = &field.default else {
                let field = &field.name;
                let message =
                    format!("`{name}` also needs a value for `{field}`, as in `{name}({field}: ...)`");
                return fail(call.name.span, message);
            };
            values.push((position, Cow::Owned(default.clone())));
        }
        Ok(values)
    }

    /// Works out a value that can have lists in it, and adds what each part of it becomes. `start` is where the parts
    /// begin.
    fn store(
        &mut self,
        expr: &ast::Expr,
        ty: Ty,
        start: usize,
        out: &mut Vec<(Range<usize>, Source)>,
    ) -> Result<()> {
        let index = match ty {
            Ty::Struct(index) if self.has_lists(ty) => index,
            _ => {
                let value = self.expect_any(expr, ty)?;
                out.push((start..start + self.types(ty).len(), Source::Value(value)));
                return Ok(());
            }
        };
        if let ast::ExprKind::Call(call) = &expr.kind
            && self.find_struct(&call.name.text) == Some(index)
        {
            for (field, value) in self.new_fields(call, index)? {
                let fields = &self.structs[index].fields;
                let before: usize = fields[..field].iter().map(|field| self.types(field.ty).len()).sum();
                let Field { ty, is_list, .. } = fields[field];
                if is_list {
                    self.store_list(&value, ty, start + before, out)?;
                } else {
                    self.store(&value, ty, start + before, out)?;
                }
            }
            return Ok(());
        }
        match self.value(expr)? {
            (Operand::Struct(StructValue::Variables(ids)), found) if found == ty => {
                self.copy(&ids, ty, start, out);
                Ok(())
            }
            (_, found) => self.wrong_struct(expr, index, found),
        }
    }

    /// The same for a field that is a list, with the type of its items.
    fn store_list(
        &mut self,
        expr: &ast::Expr,
        ty: Ty,
        start: usize,
        out: &mut Vec<(Range<usize>, Source)>,
    ) -> Result<()> {
        let range = start..start + self.types(ty).len();
        if let ast::ExprKind::List(items) = &expr.kind {
            let name = ast::Name { text: String::new(), span: expr.span };
            let (items, _) = self.list(&name, Some(ty), true, items, expr.span)?;
            out.push((range, Source::Items(items)));
            return Ok(());
        }
        let path = expr.path();
        let list =
            path.as_ref().and_then(|path| self.list_at(path).filter(|at| at.used == path.fields.len()));
        let expected = self.type_name(ty);
        match list {
            Some(list) if list.ty == ty => {
                // This takes a loop.
                self.pauses = true;
                out.push((range, Source::List(list.lists)));
                Ok(())
            }
            Some(list) => {
                fail(expr.span, format!("expected {expected}[], found {}[]", self.type_name(list.ty)))
            }
            None => {
                // For the error if it has one of its own.
                let (_, found) = self.value(expr)?;
                let found = self.type_name(found);
                fail(expr.span, format!("expected a list, such as `[]`, or the name of one, found {found}"))
            }
        }
    }

    /// Adds what the parts of a struct with lists become if it is a copy of the one in these variables and lists.
    fn copy(&mut self, ids: &[VarId], ty: Ty, start: usize, out: &mut Vec<(Range<usize>, Source)>) {
        let Ty::Struct(index) = ty else { unreachable!("only structs have lists in them") };
        self.pauses = true;
        let mut before = 0;
        for field in 0..self.structs[index].fields.len() {
            let Field { ty, is_list, .. } = self.structs[index].fields[field];
            let range = before..before + self.types(ty).len();
            before = range.end;
            let ids = &ids[range.clone()];
            let target = start + range.start..start + range.end;
            if is_list {
                out.push((target, Source::List(ids.to_vec())));
            } else if self.has_lists(ty) {
                self.copy(ids, ty, target.start, out);
            } else {
                let value = part(StructValue::Variables(ids.to_vec()), 0..ids.len(), ty);
                out.push((target, Source::Value(value)));
            }
        }
    }

    /// Declares a variable for a struct with lists in it, which starts from this.
    fn declare_with_lists(
        &mut self,
        name: &ast::Name,
        ty: Ty,
        scope: Scope,
        stored: Vec<(Range<usize>, Source)>,
    ) -> Stmt {
        if let Some(function) = &mut self.current {
            function.list.get_or_insert_with(|| name.clone());
        }
        store_in(&self.declare(&name.text, ty, false, scope), stored)
    }

    /// Fails if a call to a function has the names of fields in it.
    fn check_labels(&self, call: &ast::Call) -> Result<()> {
        match call.labels.iter().flatten().next() {
            Some(label) if !self.declared_structs.contains_key(call.name.text.as_str()) => {
                let message = "only structs take names in front of their values, as in `Point(x: 1, y: 2)`";
                fail(label.span, message)
            }
            _ => Ok(()),
        }
    }

    /// `==` or `!=`. Two texts are only equal if they are exactly the same, though Scratch would say that "07" is "7"
    /// and "A" is "a". Two structs are equal if all of their values are.
    fn equality(&mut self, op: BinaryOp, left: &ast::Expr, right: &ast::Expr) -> Result<Expr> {
        let (left_span, right_span) = (left.span, right.span);
        let (checked_left, checked_right, left_type, right_type) = match (
            self.value(left)?,
            self.value(right)?,
        ) {
            (
                (Operand::One(checked_left), Ty::One(left_type)),
                (Operand::One(checked_right), Ty::One(right_type)),
            ) if left_type == right_type || is_raw_block(left) || is_raw_block(right) => {
                (checked_left, checked_right, left_type, right_type)
            }
            ((Operand::Struct(left), Ty::Struct(index)), (Operand::Struct(right), Ty::Struct(other)))
                if index == other =>
            {
                let ty = Ty::Struct(index);
                if self.has_lists(ty) {
                    let message = format!(
                        "a `{}` has a list in it, so two of them cannot be compared; compare their fields",
                        self.type_name(ty)
                    );
                    return fail(left_span.to(right_span), message);
                }
                let types = self.types(ty);
                // Comparing texts takes a loop.
                self.pauses |= types.contains(&Type::Str);
                let same = Expr::SameStruct(Box::new(left), Box::new(right), types);
                return Ok(if op == BinaryOp::Equal { same } else { Expr::Not(Box::new(same)) });
            }
            // They are never equal, so this is always a mistake.
            ((_, left_type), (_, right_type)) => {
                let hint = match (left_type, right_type) {
                    (Ty::Struct(_), Ty::One(other)) => self.field_hint(left, left_type, Some(other)),
                    (Ty::One(other), Ty::Struct(_)) => self.field_hint(right, right_type, Some(other)),
                    (Ty::One(Type::Num), Ty::One(Type::Str)) | (Ty::One(Type::Str), Ty::One(Type::Num)) => {
                        "; use `num(...)` to turn the text into a number, or `str(...)` to turn the number \
                         into text"
                            .into()
                    }
                    (Ty::One(Type::Bool), Ty::One(Type::Str)) | (Ty::One(Type::Str), Ty::One(Type::Bool)) => {
                        "; use `str(...)` to turn the bool into text".into()
                    }
                    _ => String::new(),
                };
                let (left_type, right_type) = (self.type_name(left_type), self.type_name(right_type));
                let message = format!("a {left_type} and a {right_type} cannot be compared{hint}");
                return fail(left.span.to(right.span), message);
            }
        };
        // If only one is, the other is a Scratch block of the script, which could give any text.
        if left_type == Type::Str || right_type == Type::Str {
            // This takes a loop.
            self.pauses |= needs_letters(&checked_left, &checked_right);
            let same = Expr::SameText(Box::new(checked_left), Box::new(checked_right));
            return Ok(if op == BinaryOp::Equal { same } else { Expr::Not(Box::new(same)) });
        }
        Ok(Expr::Binary(op, Box::new(checked_left), Box::new(checked_right)))
    }

    /// `+`, which adds two numbers or joins two texts.
    fn sum(&mut self, left: &ast::Expr, right: &ast::Expr) -> Result<(Expr, Type)> {
        let (checked_left, checked_right) = (self.value(left)?, self.value(right)?);
        // A field only helps if it goes with the other side.
        let addable = |ty| match ty {
            Ty::One(ty @ (Type::Num | Type::Str)) => Some(ty),
            _ => None,
        };
        let (left_type, right_type) = (addable(checked_left.1), addable(checked_right.1));
        let checked_left = self.single(left, checked_left, right_type)?;
        let checked_right = self.single(right, checked_right, left_type)?;
        let is_text = |(_, ty): &(Expr, Type)| *ty == Type::Str;
        if !is_text(&checked_left) && !is_text(&checked_right) {
            let left = Self::has_type(left, checked_left, Type::Num)?;
            let right = Self::has_type(right, checked_right, Type::Num)?;
            return Ok((Expr::Binary(BinaryOp::Add, Box::new(left), Box::new(right)), Type::Num));
        }
        let sides = [(left, &checked_left, &checked_right), (right, &checked_right, &checked_left)];
        for (side, checked, other) in sides {
            if is_text(checked) || is_raw_block(side) {
                continue;
            }
            let ty = checked.1;
            let mut message =
                format!("`+` cannot add a {ty} to text; use `str(...)` to turn the {ty} into text");
            // Text that is written out is not meant to be a number.
            if ty == Type::Num && !matches!(other.0, Expr::Text(_)) {
                message += ", or `num(...)` to turn the text into a number";
            }
            return fail(side.span, message);
        }
        Ok((Expr::Join(Box::new(checked_left.0), Box::new(checked_right.0)), Type::Str))
    }

    /// The value that `+=` adds to the end of a text called `name`.
    fn added_text(&mut self, value: &ast::Expr, name: &str) -> Result<Expr> {
        let checked = self.value(value)?;
        let (checked, ty) = self.single(value, checked, Some(Type::Str))?;
        if ty == Type::Str || is_raw_block(value) {
            return Ok(checked);
        }
        // This is also what `++` adds, which `str(...)` does not help with.
        let hint = if matches!(checked, Expr::Number(_)) { "" } else { conversion_hint(Type::Str, ty) };
        fail(value.span, format!("`{name}` is a str, so only text can be added to it, not a {ty}{hint}"))
    }

    /// Checks both sides of an operator other than `+`, `==` and `!=`. Also returns the type of the result.
    fn operands(
        &mut self,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
        span: Span,
    ) -> Result<(Expr, Expr, Type)> {
        use BinaryOp::{
            Add, And, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Modulo, Multiply, NotEqual, Or,
            Subtract,
        };
        let (operands, result) = match op {
            Add => unreachable!("`sum` checks this"),
            Equal | NotEqual => unreachable!("`equality` checks these"),
            Subtract | Multiply | Divide | Modulo => (Type::Num, Type::Num),
            And | Or => (Type::Bool, Type::Bool),
            Greater | Less | GreaterEqual | LessEqual => {
                if let ast::ExprKind::Binary { op: Greater | Less | GreaterEqual | LessEqual, .. } = left.kind
                {
                    let message = "comparisons cannot be chained; to check a range, write `a < x && x < b`";
                    return fail(span, message);
                }
                (Type::Num, Type::Bool)
            }
        };
        Ok((self.expect(left, operands)?, self.expect(right, operands)?, result))
    }

    /// Checks a call to a function that is part of the language. Returns nothing for any other call.
    fn built_in(&mut self, call: &ast::Call) -> Result<Option<(Expr, Type)>> {
        let name = call.name.text.as_str();
        if self.is_wait(call) || self.is_show(call) || self.is_send(call) {
            return fail(call.name.span, format!("`{name}` does not return a value"));
        }
        if !matches!(name, "num" | "str" | "is_num" | PLACE_IN_ALPHABET | LOWER_LETTER | UPPER_LETTER) {
            return Ok(None);
        }
        let [arg] = &call.args[..] else {
            return fail(call.name.span, format!("`{name}` needs exactly one value"));
        };
        if name == PLACE_IN_ALPHABET {
            let letter = self.expect(arg, Type::Str)?;
            return Ok(Some((Expr::PlaceInAlphabet(Box::new(letter)), Type::Num)));
        }
        if name == LOWER_LETTER || name == UPPER_LETTER {
            let case = if name == LOWER_LETTER { Case::Lower } else { Case::Upper };
            let place = self.expect(arg, Type::Num)?;
            return Ok(Some((Expr::Letter(case, Box::new(place)), Type::Str)));
        }
        let value = self.value(arg)?;
        let value = match value {
            (Operand::Struct(value), ty) if name == "str" => {
                return Ok(Some((self.struct_text(value, ty, arg.span)?, Type::Str)));
            }
            other => other,
        };
        let (value, ty) = self.single(arg, value, None)?;
        Ok(Some(match (name, ty) {
            ("num", Type::Num) => (value, Type::Num),
            // Scratch turns whatever it adds into a number.
            ("num", _) => {
                (Expr::Binary(BinaryOp::Add, Box::new(Expr::Number(0.0)), Box::new(value)), Type::Num)
            }
            // Every Scratch value can be used as text already.
            ("str", _) => (value, Type::Str),
            (_, Type::Bool) => return fail(arg.span, "expected num or str, found bool"),
            _ => (Expr::IsNum(Box::new(value)), Type::Bool),
        }))
    }

    /// Resolves a call. Also returns the values and places that it passes. The arguments of a hook are already part of
    /// it, so it has none.
    fn call(&mut self, call: &ast::Call) -> Result<(Callee, Vec<Operand>, Vec<Place>)> {
        let name = &call.name;
        if name.text == HOOK_VOID || name.text == HOOK_RETURN {
            return Ok((Callee::Hook(self.hook(call)?), Vec::new(), Vec::new()));
        }
        let mut args = Vec::new();
        let mut types = Vec::new();
        let mut places = Vec::new();
        for (index, arg) in call.args.iter().enumerate() {
            let takes_list = |function: &Function| {
                function.name == name.text && function.types.get(index).is_some_and(|taken| taken.is_list())
            };
            if self.functions.iter().any(takes_list)
                && let Some(path) = arg.path()
                && let Some(ListAt { lists, ty, used }) = self.list_at(&path)
                && used == path.fields.len()
            {
                types.push(Taken { ty, kind: TakenKind::List });
                places.push(Place { parts: lists, is_item: false, position: args.len() });
                continue;
            }
            let (arg, ty) = self.value(arg)?;
            args.push(arg);
            types.push(Taken { ty, kind: TakenKind::Value });
        }
        if SHOW_FUNCTIONS.contains(&name.text.as_str())
            && self.find_function(&name.text, &types).is_none()
            && let [Taken { ty: ty @ Ty::Struct(_), kind: TakenKind::Value }, rest @ ..] = &types[..]
        {
            let text = Taken { ty: Ty::One(Type::Str), kind: TakenKind::Value };
            let as_text: Vec<Taken> = std::iter::once(&text).chain(rest).copied().collect();
            if self.find_function(&name.text, &as_text).is_some() {
                let Operand::Struct(value) = args.remove(0) else { unreachable!("it is a struct") };
                args.insert(0, Operand::One(self.struct_text(value, *ty, call.args[0].span)?));
                types = as_text;
            }
        }
        let Some(id) = self.find_function(&name.text, &types) else {
            let mut message = format!("function `{}` does not exist", self.signature(&name.text, &types));
            let similar: Vec<String> = self
                .functions
                .iter()
                .filter(|function| function.name == name.text)
                .map(|function| format!("`{}`", function.signature))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if !similar.is_empty() {
                message += &format!("; there is {}", similar.join(" and "));
                message += self.argument_hint(&name.text, &types);
            } else if self.declared.contains(name.text.as_str()) {
                message = format!("`{0}` is declared further down; move `fn {0}` above this line", name.text);
            } else if self.declared_structs.contains_key(name.text.as_str()) {
                message = declared_later(&name.text);
            } else if let Some((_, params)) =
                LIST_FUNCTIONS.iter().find(|(list_function, _)| *list_function == name.text)
            {
                let params: String = params.iter().map(|param| format!(", {param}")).collect();
                message = format!("`{0}` needs a list first, as in `{0}(my_list{params})`", name.text);
            } else if name.text == "join" {
                message += "; use `+` to join text, as in `\"Hi \" + name`";
            } else if call.is_method {
                message += &format!("; `x.{0}(...)` is another way to write `{0}(x, ...)`", name.text);
            }
            return fail(name.span, message);
        };
        if self.functions[id.0].is_text_search()
            && let [Operand::One(text), Operand::One(part)] = &args[..]
            && (has_no_case(text) || has_no_case(part))
        {
            // One block gives the right answer.
            let slots = args.into_iter().zip(["STRING1", "STRING2"]).map(|(arg, key)| {
                let Operand::One(value) = arg else { unreachable!("both are texts") };
                Slot { key: key.into(), kind: SlotKind::Input(Type::Str), is_number: false, value }
            });
            let hook = Hook { opcode: "operator_contains".into(), slots: slots.collect() };
            return Ok((Callee::Hook(hook), Vec::new(), Vec::new()));
        }
        let (args, places) = self.with_refs(id, args, places, call)?;
        self.calls.insert(id.0);
        if self.functions[id.0].from_stage && !self.from_stage {
            self.functions[id.0].first_call.get_or_insert(name.span);
        }
        self.pauses |= self.functions[id.0].pauses;
        if let Some(cause) = self.functions[id.0].sprite_only.clone() {
            self.need_sprite(&name.text, &cause, name.span)?;
        }
        if let Some(cause) = self.functions[id.0].needs_refresh.clone() {
            self.need_refresh(&name.text, &cause, name.span)?;
        }
        if let Some(current) = &mut self.current
            && current.id == id
        {
            current.calls_itself = true;
            let own = &self.functions[id.0].places;
            if places.iter().any(|place| place.is_item)
                || !places.iter().map(|place| &place.parts).eq(own.iter().map(|place| &place.parts))
            {
                // There would have to be a custom block for each place that this could end up with.
                let message = format!(
                    "`{}` can only call itself with the lists and `ref` parameters that it was given, in the same \
                     order",
                    name.text
                );
                return fail(name.span, message);
            }
            // Scratch lets other scripts run whenever a custom block runs itself.
            self.pauses = true;
        }
        if let FunctionBody::Binding(hook) = &self.functions[id.0].body {
            for slot in &hook.slots {
                if let Expr::Param(index) = &slot.value
                    && let Operand::One(arg) = &args[*index]
                {
                    let span = call.args[*index].span;
                    check_slot(arg, &slot.kind, span)?;
                    note_name(&mut self.sent, &mut self.names, &slot.kind, arg, span);
                }
            }
        }
        Ok((Callee::Function(id), args, places))
    }

    /// Turns the values for `ref` parameters into places.
    fn with_refs(
        &self,
        id: FunctionId,
        args: Vec<Operand>,
        mut lists: Vec<Place>,
        call: &ast::Call,
    ) -> Result<(Vec<Operand>, Vec<Place>)> {
        let function = &self.functions[id.0];
        if function.types.iter().all(|taken| taken.kind != TakenKind::Ref) {
            return Ok((args, lists));
        }
        let (mut values, mut places) = (Vec::new(), Vec::new());
        let mut args = args.into_iter();
        lists.reverse();
        for (taken, written) in function.types.iter().zip(&call.args) {
            let position = values.len();
            if taken.is_list() {
                places.push(Place { position, ..lists.pop().expect("each list has a place") });
                continue;
            }
            let arg = args.next().expect("the types fit");
            if taken.kind == TakenKind::Value {
                values.push(arg);
                continue;
            }
            let (parts, index) = match arg {
                Operand::One(Expr::Variable(id)) => (vec![id], None),
                Operand::One(Expr::Item(list, index)) => (vec![list], Some(index)),
                Operand::Struct(StructValue::Variables(ids)) => (ids, None),
                Operand::Struct(StructValue::Item(lists, index)) => (lists, Some(index)),
                Operand::One(Expr::Param(_)) | Operand::Struct(StructValue::Params(_)) => {
                    let message = format!(
                        "`{}` changes this, but it is a parameter; write `ref` in front of its type to change what \
                         this function is given, or copy it to a variable first",
                        call.name.text
                    );
                    return fail(written.span, message);
                }
                _ => {
                    let message = format!(
                        "`{}` changes this, so it has to be a variable, an item of a list, or a field of one",
                        call.name.text
                    );
                    return fail(written.span, message);
                }
            };
            places.push(Place { parts, is_item: index.is_some(), position });
            values.extend(index.map(|index| Operand::One(*index)));
        }
        Ok((values, places))
    }

    /// How to fix the first wrong argument, if there is only one function the call can mean.
    fn argument_hint(&self, name: &str, args: &[Taken]) -> &'static str {
        let mut candidates = self.functions.iter().filter(|f| f.name == name && f.types.len() == args.len());
        let (Some(function), None) = (candidates.next(), candidates.next()) else { return "" };
        match function.types.iter().zip(args).find(|(expected, found)| !expected.fits(**found)) {
            Some((
                Taken { ty: Ty::One(expected), kind: TakenKind::Value },
                Taken { ty: Ty::One(found), kind: TakenKind::Value },
            )) => conversion_hint(*expected, *found),
            _ => "",
        }
    }

    /// Reads the arguments of a hook call:
    /// `opcode, (key, value | "FIELD_BEGIN", choices.., "FIELD_END", "fields", key, value
    ///         | "FIELD_BEGIN", choices.., "FIELD_END", "inputs", menu opcode, key, value)..`
    fn hook(&mut self, call: &ast::Call) -> Result<Hook> {
        let mut args = HookArgs { args: call.args.iter(), call: call.name.span };
        let (opcode, opcode_span) = args.literal("the opcode of a Scratch block")?;
        let block = blocks::find(&opcode);
        if block.is_none() && !blocks::is_unchecked(&opcode) {
            return fail(opcode_span, format!("\"{opcode}\" is not a Scratch block that can be used here"));
        }
        self.pauses |= blocks::pauses(&opcode);
        if blocks::needs_refresh(&opcode) {
            self.need_refresh(&opcode, &opcode, opcode_span)?;
        }
        if let Some(block) = &block {
            if block.returns_value != (call.name.text == HOOK_RETURN) {
                let (problem, hook) = match block.returns_value {
                    true => ("returns a value", HOOK_RETURN),
                    false => ("does not return a value", HOOK_VOID),
                };
                return fail(call.name.span, format!("\"{opcode}\" {problem}, so it needs `{hook}`"));
            }
            if block.sprite_only {
                self.need_sprite(&opcode, &opcode, opcode_span)?;
            }
        }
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
                let (area, area_span) = args.literal("\"inputs\" or \"fields\"")?;
                choices = Some(match area.as_str() {
                    "fields" if names.is_empty() => return fail(word_span, "this menu has no options"),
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
            let mut kind = choices.unwrap_or(SlotKind::Input(ty));
            if let Some(block) = &block {
                let Some((_, shape)) = block.slots.iter().find(|(name, _)| *name == key) else {
                    let names: Vec<_> = block.slots.iter().map(|(name, _)| format!("\"{name}\"")).collect();
                    let known = if names.is_empty() { "nothing".into() } else { names.join(" and ") };
                    return fail(key_span, format!("\"{opcode}\" has no \"{key}\"; it takes {known}"));
                };
                kind = match (shape, kind) {
                    (SlotShape::Color, SlotKind::Input(_)) => SlotKind::Color,
                    (SlotShape::Message, SlotKind::Input(_)) => SlotKind::Message,
                    (SlotShape::Value | SlotShape::Menu(_), kind @ SlotKind::Input(_)) => kind,
                    (SlotShape::Field, kind @ SlotKind::Field(_)) => kind,
                    (SlotShape::Menu(menu), kind @ SlotKind::Menu(..)) => {
                        if matches!(&kind, SlotKind::Menu(given, _) if given != menu) {
                            return fail(key_span, format!("the menu block of \"{key}\" is \"{menu}\""));
                        }
                        kind
                    }
                    (SlotShape::Field, _) => {
                        return fail(key_span, format!("\"{key}\" is a menu, so it needs \"fields\""));
                    }
                    (SlotShape::Menu(menu), _) => {
                        let message = format!("\"{key}\" needs \"inputs\" and the menu block \"{menu}\"");
                        return fail(key_span, message);
                    }
                    (SlotShape::Value | SlotShape::Color | SlotShape::Message, _) => {
                        return fail(key_span, format!("\"{key}\" is not a menu, so it only needs a value"));
                    }
                };
            }
            // Inside a binding, a parameter stands for whatever each call passes, which is checked there.
            let filled_in_later = self.current.as_ref().is_some_and(|function| function.is_binding)
                && matches!(checked, Expr::Param(_));
            if !filled_in_later {
                check_slot(&checked, &kind, value.span)?;
                note_name(&mut self.sent, &mut self.names, &kind, &checked, value.span);
            }
            slots.push(Slot { key, kind, is_number: ty == Type::Num, value: checked });
        }
        let given = |name: &str| slots.iter().any(|slot| slot.key == name);
        if let Some(block) = &block
            && let Some((missing, _)) = block.slots.iter().find(|(name, _)| !given(name))
        {
            return fail(opcode_span, format!("\"{opcode}\" also needs \"{missing}\""));
        }
        Ok(Hook { opcode, slots })
    }

    fn find_param(&self, name: &str) -> Option<&Param> {
        self.current.as_ref()?.params.iter().find(|param| param.name == name)
    }

    fn find_variable(&self, name: &str) -> Option<&Binding> {
        self.visible.iter().rev().map(|index| &self.bindings[*index]).find(|binding| binding.name == name)
    }

    /// Makes a variable visible until the end of the current block. Returns the Scratch variables that hold it.
    fn declare(&mut self, name: &str, ty: Ty, is_list: bool, scope: Scope) -> Vec<VarId> {
        let parts = self.parts(name, ty, is_list);
        let parts: Vec<VarId> = parts
            .into_iter()
            .map(|part| self.scratch_variable(&part.path, part.ty, part.is_list, scope))
            .collect();
        self.visible.push(self.bindings.len());
        self.bindings.push(Binding { name: name.into(), ty, is_list, scope, parts: parts.clone() });
        parts
    }

    /// A Scratch variable for something that is being declared.
    fn scratch_variable(&mut self, name: &str, ty: Type, is_list: bool, scope: Scope) -> VarId {
        // One from a block that has ended is not needed any more, unless other scripts can see it.
        let ended = self.variables.iter().enumerate().position(|(index, variable)| {
            !matches!(scope, Scope::Stage | Scope::TopLevel)
                && (variable.name.as_str(), variable.ty, variable.is_list, variable.scope)
                    == (name, ty, is_list, scope)
                && !self.visible.iter().any(|binding| self.bindings[*binding].parts.contains(&VarId(index)))
        });
        if ended.is_none() {
            self.variables.push(Variable { name: name.into(), ty, is_list, scope, kept: None });
        }
        VarId(ended.unwrap_or(self.variables.len() - 1))
    }

    /// Where a variable declared at this point belongs.
    fn scope(&self) -> Scope {
        match (&self.current, self.event) {
            (Some(function), _) => Scope::Function(function.id),
            (None, Some(event)) => Scope::Event(event),
            (None, None) => Scope::TopLevel,
        }
    }

    /// The error for a variable that does not exist here.
    fn missing_variable(&self, name: &str) -> String {
        if let Some(index) = self.find_struct(name) {
            return format!("`{name}` is a struct; create one with `{}`", self.example(index));
        }
        if self.declared_structs.contains_key(name) {
            return declared_later(name);
        }
        let here = self.scope();
        let in_event = |scope| matches!(scope, Scope::Event(_));
        if self.bindings.iter().any(|binding| binding.name == name && binding.scope == here) {
            format!(
                "variable `{name}` only exists inside the `{{ }}` that declares it; to use it here, declare it before the `{{`"
            )
        } else if self.declared_variables.contains(name) {
            format!("variable `{name}` is declared further down; move it above this line")
        } else if self.bindings.iter().any(|binding| binding.name == name && in_event(binding.scope)) {
            format!(
                "variable `{name}` only exists inside the `on` block that declares it; to share it, declare it above every `on` block"
            )
        } else {
            format!("variable `{name}` does not exist")
        }
    }

    /// Prefers the last one, because a function of the script hides one of the library.
    fn find_function(&self, name: &str, args: &[Taken]) -> Option<FunctionId> {
        self.functions
            .iter()
            .rposition(|function| {
                function.name == name
                    && function.types.len() == args.len()
                    && function.types.iter().zip(args).all(|(taken, arg)| taken.fits(*arg))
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

/// The values of a struct that belong to a field with this type, which can be a struct too.
fn part(value: StructValue, range: Range<usize>, ty: Ty) -> Operand {
    let value = match value {
        StructValue::Variables(variables) => StructValue::Variables(variables[range].to_vec()),
        StructValue::Params(all) => StructValue::Params(all.start + range.start..all.start + range.end),
        StructValue::Item(lists, index) => StructValue::Item(lists[range].to_vec(), index),
        StructValue::Part(value, all) => {
            StructValue::Part(value, all.start + range.start..all.start + range.end)
        }
        StructValue::New(..) | StructValue::Call(_) => StructValue::Part(Box::new(value), range),
    };
    if matches!(ty, Ty::Struct(_)) {
        return Operand::Struct(value);
    }
    Operand::One(match value {
        StructValue::Variables(variables) => Expr::Variable(variables[0]),
        StructValue::Params(range) => Expr::Param(range.start),
        StructValue::Item(lists, index) => Expr::Item(lists[0], index),
        StructValue::Part(value, range) => Expr::Part(value, range.start),
        StructValue::New(..) | StructValue::Call(_) => unreachable!("these were wrapped above"),
    })
}

/// Whether every single value is written out in the script.
impl Source {
    fn is_written_out(&self) -> bool {
        match self {
            Source::Value(value) => is_written_out(value),
            Source::Items(items) => items.iter().all(is_written_out),
            Source::List(_) => false,
        }
    }
}

/// Sets these variables and lists. The ranges are positions among them.
fn store_in(ids: &[VarId], stored: Vec<(Range<usize>, Source)>) -> Stmt {
    let stored = stored.into_iter().map(|(range, value)| Stored { ids: ids[range].to_vec(), value });
    Stmt::Store(stored.collect())
}

/// What Scratch lists start from, if their items are written out. Structs have a list for each part of them.
fn initial_lists(ids: Vec<VarId>, items: Vec<Operand>) -> Vec<(VarId, Initial)> {
    let mut lists: Vec<(VarId, Vec<Expr>)> = ids.into_iter().map(|id| (id, Vec::new())).collect();
    for item in items {
        lists.iter_mut().zip(single_values(item)).for_each(|((_, list), value)| list.push(value));
    }
    lists.into_iter().map(|(id, items)| (id, Initial::List(items))).collect()
}

/// The error for a list where only a value works.
fn not_a_value(list: &str) -> String {
    format!("`{list}` is a list, which cannot be used as a value; use one of its items, as in `{list}[0]`")
}

fn is_written_out(value: &Operand) -> bool {
    match value {
        Operand::One(value) => matches!(value, Expr::Number(_) | Expr::Text(_) | Expr::Bool(_)),
        Operand::Struct(StructValue::New(fields, _)) => fields.iter().all(is_written_out),
        Operand::Struct(_) => false,
    }
}

/// The single values of something that is written out.
fn single_values(value: Operand) -> Vec<Expr> {
    match value {
        Operand::One(value) => vec![value],
        Operand::Struct(StructValue::New(fields, _)) => fields.into_iter().flat_map(single_values).collect(),
        Operand::Struct(value) => unreachable!("not written out: {value:?}"),
    }
}

fn declared_later(name: &str) -> String {
    format!("struct `{name}` is declared further down; move it above this line")
}

/// Remembers a written-out name, to be checked once the rest of the project is known.
fn note_name(
    sent: &mut Vec<MessageUse>,
    names: &mut Vec<NameUse>,
    slot: &SlotKind,
    value: &Expr,
    span: Span,
) {
    if let SlotKind::Message = slot {
        sent.push(MessageUse { name: written_parts(value), values: Vec::new(), span });
    }
    let Expr::Text(name) = value else { return };
    if let SlotKind::Menu(menu, _) = slot
        && let Some((kind, others)) = NameKind::of_menu(menu)
        && !others.contains(&name.as_str())
    {
        names.push(NameUse { kind, name: name.clone(), span, function: None, from_stage: false });
    }
}

/// The parts of a text that are written out, with nothing for each one that is worked out in between.
fn written_parts(value: &Expr) -> Vec<Option<String>> {
    match value {
        Expr::Text(text) => vec![Some(text.clone())],
        Expr::Number(value) => vec![Some(number_text(*value))],
        Expr::Bool(value) => vec![Some(value.to_string())],
        Expr::Join(left, right) => {
            let mut parts = written_parts(left);
            for part in written_parts(right) {
                match (parts.last_mut(), part) {
                    (Some(Some(before)), Some(text)) => *before += &text,
                    (Some(None), None) => {}
                    (_, part) => parts.push(part),
                }
            }
            parts
        }
        _ => vec![None],
    }
}

/// Checks a value that is written out against what its slot takes.
fn check_slot(value: &Expr, kind: &SlotKind, span: Span) -> Result<()> {
    let text = match value {
        Expr::Join(..) if matches!(kind, SlotKind::Message) => match &written_parts(value)[..] {
            [Some(text)] => Some(text.clone()),
            _ => None,
        },
        Expr::Text(text) => Some(text.clone()),
        Expr::Number(value) => Some(number_text(*value)),
        _ => None,
    };
    let choices = match (kind, &text) {
        // This menu is fixed when the project is built. The other kinds also take values that change.
        (SlotKind::Field(_), None) => {
            return fail(span, "this value picks a menu option, so it must be written as a literal");
        }
        (SlotKind::Color, Some(text)) => {
            let digits = text.strip_prefix('#').unwrap_or("");
            if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
                return fail(span, "expected a color, written like \"#ff0000\" for red");
            }
            return Ok(());
        }
        (SlotKind::Message, Some(text)) => {
            if text.trim().is_empty() {
                return fail(span, "a message needs a name");
            }
            if text.eq_ignore_ascii_case(STARTED_MESSAGE) {
                return fail(span, format!("\"{text}\" is used by `on started`; choose another name"));
            }
            return Ok(());
        }
        (SlotKind::Input(_), _) | (_, None) => return Ok(()),
        (SlotKind::Field(choices) | SlotKind::Menu(_, choices), Some(_)) => choices,
    };
    let text = text.unwrap_or_default();
    if choices.is_empty() || choices.contains(&text) {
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

/// Nothing says what a raw Scratch block returns, so the script is trusted to use it as the right type.
fn is_raw_block(expr: &ast::Expr) -> bool {
    matches!(&expr.kind, ast::ExprKind::Call(call) if call.name.text == HOOK_RETURN)
}

/// Whether Scratch might read a text as a number. It compares two texts as numbers if it can read both that way.
fn may_be_number(text: &Expr) -> bool {
    match text {
        Expr::Text(text) => looks_like_number(text),
        _ => true,
    }
}

pub fn looks_like_number(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit()) || text.contains("Infinity")
}

/// Whether a text is written out, and has no letters that could be upper or lower case.
fn has_no_case(text: &Expr) -> bool {
    match text {
        Expr::Text(text) => is_caseless(text),
        Expr::Number(number) => is_caseless(&number_text(*number)),
        _ => false,
    }
}

/// Whether `==` has to go through two texts letter by letter, because Scratch's own way could be wrong about them.
pub fn needs_letters(left: &Expr, right: &Expr) -> bool {
    let are_known = matches!((left, right), (Expr::Text(_), Expr::Text(_)));
    !are_known && !has_no_case(left) && !has_no_case(right)
}

/// How to get a value of the expected type, to go at the end of an error message.
fn conversion_hint(expected: Type, found: Type) -> &'static str {
    match (expected, found) {
        (Type::Num, Type::Str) => "; use `num(...)` to turn text into a number",
        (Type::Str, _) => "; use `str(...)` to turn it into text",
        (Type::Bool, _) => "; write a comparison, such as `a == 1`",
        (Type::Num, _) => "",
    }
}

/// A `while` body may be skipped, and so may one half of an `if`, so an `if` only counts if both halves return.
fn always_returns(statements: &[Stmt]) -> bool {
    statements.iter().any(|statement| match statement {
        Stmt::Return(_) => true,
        Stmt::If(_, body, otherwise) => always_returns(body) && always_returns(otherwise),
        _ => false,
    })
}

//! Checks names and types, and resolves every name to the thing it refers to.

mod advance;
mod generics;
mod homes;
mod labels;
mod loops;
mod switches;
mod tables;
mod templates;

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;

use self::generics::Generic;
use self::homes::{Declaration, Kind, only_elsewhere};
use self::tables::CopiedItem;
use self::templates::{SharedType, Version};
use crate::blocks::{self, SlotShape};
use crate::diagnostics::{Result, Span, fail};
use crate::fold;
use crate::letters::is_caseless;
use crate::lost;
use crate::lower::Operator;
use crate::order;
pub use crate::syntax::ast::Type;
use crate::syntax::ast::{self, BinaryOp, File, Home, Kept, number_text};
use crate::syntax::parser::parse;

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

/// Help to find mistakes while the project runs. They take values of every type, and `assert` knows its line in the script.
const PRINT: &str = "print";
const ASSERT: &str = "assert";

const NO_LISTS_IN_MESSAGES: &str = "a message cannot bring a list; put it in the stage's script, outside every `{ }`, where every sprite can use it";

/// Creates a clone of the sprite itself, which can get values. Any other script could create two clones before the first one
/// has read its values.
const CREATE_CLONE: &str = "create_clone";
const CREATE_CLONE_OF: &str = "create_clone_of";
const NO_LISTS_FOR_CLONES: &str = "a clone cannot get a list; it has a copy of every list of its sprite, so it is enough to give it the number of an item";

const EVENTS: [&str; 11] = [
    "started",
    "clicked",
    "cloned",
    "key_pressed",
    "received",
    "backdrop",
    "timer_above",
    "loudness_above",
    "video_motion_above",
    "makey_key_pressed",
    "makey_code_pressed",
];

/// Stands for any other event of an extension, as `HOOK_VOID` does for blocks.
const HOOK_HAT: &str = "__scratch_hat_hook";

/// The keys that a Makey Makey has, and what its extension calls them.
const MAKEY_KEYS: [(&str, &str); 11] = [
    ("space", "SPACE"),
    ("up arrow", "UP"),
    ("down arrow", "DOWN"),
    ("right arrow", "RIGHT"),
    ("left arrow", "LEFT"),
    ("w", "w"),
    ("a", "a"),
    ("s", "s"),
    ("d", "d"),
    ("f", "f"),
    ("g", "g"),
];

/// Scratch ignores all others.
const MAX_CLOUD_VARIABLES: usize = 10;

/// Functions that are part of the language, besides the conversions `num` and `str`, which are keywords.
const BUILT_IN: [&str; 1] = ["is_num"];

/// These read the lists in `letters`, and are only there for the library.
const PLACE_IN_ALPHABET: &str = "__place_in_alphabet";
const LOWER_LETTER: &str = "__lower_letter";
const UPPER_LETTER: &str = "__upper_letter";

/// A value as text, written like it is in a script. Only for the library.
const AS_WRITTEN: &str = "__as_written";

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

/// Other built-in functions that can do the same, because they do not change the list.
const FIELD_READERS: [&str; 4] = ["join", "max", "min", "sum"];

/// The function of the library that can also sort a list by one field of its items, as in `sort(enemies.hp)`.
const SORT: &str = "sort";

/// Functions that take a list of any type first, and examples of the other arguments.
const GENERIC_FUNCTIONS: [(&str, &[&str]); 9] = [
    ("add_all", &["other_list"]),
    ("fill", &["0", "10"]),
    (IS_EMPTY, &[]),
    ("join", &["\", \""]),
    ("pop", &[]),
    ("random_item", &[]),
    ("reverse", &[]),
    ("shuffle", &[]),
    (SLICE, &["0", "3"]),
];

/// The only one of these that also takes lists with lists in them.
const IS_EMPTY: &str = "is_empty";

/// The only one of these that returns a list, which has the same type as the one it gets.
const SLICE: &str = "slice";
const GENERIC: &str = include_str!("lists.spc");

/// The function of the library that only gives a number with decimals if one of its limits is written with a `.`.
const RANDOM: &str = "random";

/// Functions of the library that show a text or number, and also take a struct, which they show as `str(...)` does.
pub const SHOW_FUNCTIONS: [&str; 4] = ["say", "say_for", "think", "think_for"];

/// Goes behind the error for a name that a sprite cannot use again.
const SHARED_BY_STAGE: &str = ": the stage's script declares it, and shares it with every sprite";

/// The functions that change lists of lists.
const ROWS: &str = include_str!("rows.spc");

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
    /// The position of an enum in the script. In Scratch, it is the name of its value, as a text.
    Enum(usize),
}

#[derive(Debug, Clone, Default)]
struct Struct {
    name: String,
    home: Home,
    /// Where its name is, in the script that declares it.
    span: Span,
    fields: Vec<Field>,
    /// What is in it, which includes what is in the structs in it.
    parts: Vec<Part>,
    /// If this is a list of lists, the type of the items in those. The first field has the items of all rows, and the
    /// second one how many there are up to the end of each row.
    grid: Option<Ty>,
    /// If this is a list of structs with lists in them, the position of that struct. See `tables`.
    table: Option<usize>,
    /// If this is a struct for every type, how the script declares it. See `templates`.
    template: Option<Rc<ast::Struct>>,
    /// If this is one of those for certain types, which one.
    version: Option<Version>,
}

#[derive(Debug, Clone)]
struct Enum {
    name: String,
    home: Home,
    values: Vec<String>,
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

/// A list of lists that a path leads to.
struct Grid {
    /// The type of the items in its rows.
    item: Ty,
    /// The Scratch lists with the items of all rows.
    items: Vec<VarId>,
    /// The one that says where each row ends.
    ends: VarId,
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
    /// Holds the lists that the last function returned, until the script puts them somewhere else.
    Returned,
    /// Holds what a function that calls itself passes on to the next call. See `Instances::passed`.
    Passed,
    /// Only for a value that is worked out before anything runs, so the project does not have it.
    Advance,
}

/// A variable or list as the script knows it.
#[derive(Debug, Clone)]
struct Binding {
    name: String,
    /// What it is called in Scratch. For a struct, this is what the names of its values start with.
    shown: String,
    /// Only for what is outside every function and `on` block.
    home: Option<Home>,
    /// For a list, the type of its items.
    ty: Ty,
    is_list: bool,
    scope: Scope,
    /// The Scratch variables that hold it. A constant has none.
    parts: Vec<VarId>,
    /// If it is a constant, its value, which is written out. One with a list in it has variables instead.
    constant: Option<Operand>,
    is_constant: bool,
    /// Whether it counts the rounds of a loop, so that only the loop itself can change it.
    is_counter: bool,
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
    /// Whether it belongs to a constant, so that nothing changes it.
    pub is_constant: bool,
    /// Whether it has the values of an enum, so that it is only there if something needs them.
    pub is_enum: bool,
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
    /// The types of the values that its clones get.
    pub clone_values: Vec<String>,
    /// What other targets can see if this is the stage's script.
    pub shared: Shared,
    /// The functions for every type that nothing calls.
    pub uncalled: Vec<(String, Span)>,
    /// The structs that it declares, but does not use, and where.
    pub unused_structs: Vec<(String, Span)>,
    pub warnings: Vec<Warning>,
    pub item_uses: Vec<ItemUse>,
    pub displays: Vec<DisplayUse>,
    /// The structs of the stage that it uses, if this is the script of a sprite.
    pub structs_from_stage: BTreeSet<String>,
    /// Where the calls are that are statements in the script. The others leave something that it uses.
    pub statement_calls: BTreeSet<usize>,
}

/// Something in a script that is allowed, but most likely a mistake.
#[derive(Debug, Clone)]
pub struct Warning {
    pub message: String,
    pub span: Span,
    /// Whether it is in a function of the stage, though this is the script of a sprite.
    pub from_stage: bool,
}

/// How a variable or list looks while it is on the stage. Blocks can only show and hide it, so it is always the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    /// Where its top left corner is, counted like the positions of sprites.
    pub place: Option<(f64, f64)>,
    /// The width and height of a list.
    pub size: Option<(f64, f64)>,
    pub style: DisplayStyle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayStyle {
    Normal,
    /// Only the value, and not the name.
    Large,
    /// Lets people change the value.
    Slider {
        min: f64,
        max: f64,
        is_whole: bool,
    },
}

/// A `show(...)` that says how the display looks.
#[derive(Debug, Clone)]
pub struct DisplayUse {
    pub variable: VarId,
    pub display: Display,
    pub span: Span,
    pub from_stage: bool,
}

/// A place in a script with an item whose number is known.
#[derive(Debug, Clone)]
pub struct ItemUse {
    pub list: VarId,
    /// How the script writes the list.
    pub name: String,
    pub index: usize,
    pub span: Span,
    pub from_stage: bool,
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
    /// Whether it is the name of a sprite to clone.
    pub is_cloned: bool,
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
    enums: Vec<Enum>,
    /// The rest, in the order in which it is declared. Constants come first.
    items: Vec<SharedItem>,
}

#[derive(Debug)]
enum SharedItem {
    Variable(SharedVariable),
    Constant(String, Ty, Operand, Home),
    /// Checked again for every sprite. The blocks of a function have to be in the sprite that uses it.
    Function(ast::Function),
}

/// A top-level variable, or a constant with a list in it.
#[derive(Debug)]
struct SharedVariable {
    name: String,
    /// See `Binding::shown`.
    shown: String,
    ty: Ty,
    is_list: bool,
    kept: Option<Kept>,
    is_constant: bool,
    /// For a constant, what each part of it holds.
    values: Vec<Initial>,
    home: Home,
}

impl SharedItem {
    fn home(&self) -> Home {
        match self {
            SharedItem::Variable(variable) => variable.home,
            SharedItem::Constant(_, _, _, home) => *home,
            SharedItem::Function(function) => function.home,
        }
    }
}

/// What scripts can read of the variables of sprites, as in `cat.hp`.
#[derive(Debug, Default)]
pub struct Sprites {
    /// By name. Nothing for one with an error in its declarations.
    known: BTreeMap<String, Option<BTreeMap<String, Readable>>>,
    /// The Scratch variables that have another name than in the script, by sprite and by how the script writes them.
    pub renamed: BTreeMap<String, BTreeMap<String, String>>,
}

/// A variable of a sprite, or a field of one, as other scripts see it.
#[derive(Debug)]
enum Readable {
    Value(Ty),
    Constant(SharedType, Operand),
    /// The type is missing if only this sprite knows the struct.
    Struct {
        name: String,
        ty: Option<SharedType>,
        fields: Vec<(String, Readable)>,
    },
    /// The name of an enum that only this sprite knows.
    OwnEnum(String),
    List,
    /// Something that only one file of the sprite can use.
    Private,
}

impl Sprites {
    pub fn has_sprites(&self) -> bool {
        !self.known.is_empty()
    }

    /// Adds a sprite with what it declares. `stage` has the structs and enums that every script knows.
    pub fn add(&mut self, name: &str, declared: Option<&Shared>, stage: &Shared) {
        let variables = declared.map(|declared| {
            // Ones for all files come last, so that they replace private ones with the same name.
            let (private, others): (Vec<_>, Vec<_>) =
                declared.items.iter().partition(|item| item.home().is_private);
            let variables = private.into_iter().chain(others).filter_map(|item| match item {
                SharedItem::Variable(SharedVariable { name, .. }) | SharedItem::Constant(name, ..)
                    if item.home().is_private =>
                {
                    Some((name.clone(), Readable::Private))
                }
                SharedItem::Variable(SharedVariable { name, ty, is_list, .. }) => {
                    Some((name.clone(), declared.readable(*ty, *is_list, stage)))
                }
                SharedItem::Constant(name, ty, value, _) => {
                    let readable = match declared.readable(*ty, false, stage) {
                        Readable::Value(ty) => Readable::Constant(SharedType::Same(ty), value.clone()),
                        Readable::Struct { ty: Some(ty), .. } => Readable::Constant(ty, value.clone()),
                        other => other,
                    };
                    Some((name.clone(), readable))
                }
                SharedItem::Function(_) => None,
            });
            variables.collect()
        });
        self.known.insert(name.into(), variables);
    }
}

impl Shared {
    /// What other sprites see of a variable of this type. `self` starts with the structs and enums of the stage.
    fn readable(&self, ty: Ty, is_list: bool, stage: &Shared) -> Readable {
        match ty {
            _ if is_list => Readable::List,
            Ty::Enum(index) if index >= stage.enums.len() => {
                Readable::OwnEnum(self.enums[index].name.clone())
            }
            Ty::One(_) | Ty::Enum(_) => Readable::Value(ty),
            Ty::Struct(index) => {
                let Struct { name, fields, grid, table, .. } = &self.structs[index];
                if grid.is_some() || table.is_some() {
                    return Readable::List;
                }
                let fields = fields
                    .iter()
                    .map(|field| (field.name.clone(), self.readable(field.ty, field.is_list, stage)))
                    .collect();
                Readable::Struct {
                    name: name.clone(),
                    ty: templates::shared_type(&self.structs, ty, stage.structs.len(), stage.enums.len()),
                    fields,
                }
            }
        }
    }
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
    /// The name of the function that this is in, if any.
    pub function: Option<Span>,
    /// Whether it is in a function of the stage, though this is the script of a sprite.
    pub from_stage: bool,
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
    Hat(Hat),
}

/// A block of an extension that starts a script.
#[derive(Debug, Clone, PartialEq)]
pub struct Hat {
    pub opcode: String,
    pub inputs: Vec<(String, HatInput)>,
    /// A short name for the event.
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HatInput {
    Number(f64),
    Text(String),
    /// A menu built into the block.
    Field(String),
    /// The opcode of a menu that is a block of its own, and the choice.
    Menu(String, String),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    home: Home,
    /// Its name and the types it takes, as in `say(str)`.
    pub signature: String,
    /// What it takes in Scratch. A struct is a parameter for each value in it. `places` are not here.
    pub params: Vec<(String, Type)>,
    /// What it takes in the script.
    types: Vec<Taken>,
    /// The names of these.
    names: Vec<String>,
    /// For each of these, what it is if a call leaves it out. Always written out.
    defaults: Vec<Option<Operand>>,
    /// The lists and `ref` parameters. These are placeholders, unless `instances` has filled them in.
    pub places: Vec<Place>,
    /// Goes behind the name in the editor if there are several versions of the function, for different places.
    pub instance: String,
    returns: Option<Ty>,
    /// Whether it returns a list of these.
    returns_list: bool,
    /// How many single values it returns. For lists, and structs with lists in them, it leaves everything in variables
    /// and lists instead.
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
    /// Whether it is a function for every type, made for one of them. Only calls to that function can use it.
    pub is_version: bool,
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
    /// The functions that it can lead to and that can lead back to it, with itself. Empty if it never calls itself.
    pub cycle: BTreeSet<usize>,
    /// The same number for all versions of the functions in a cycle.
    pub circle: Option<usize>,
}

impl Function {
    /// Whether it calls itself, directly or through other functions.
    pub fn calls_itself(&self) -> bool {
        !self.cycle.is_empty()
    }

    /// Whether the screen does not update while it runs.
    pub fn runs_at_once(&self) -> bool {
        self.no_refresh || self.in_library
    }

    /// Whether it returns a struct or list, which is always a copy.
    pub fn returns_copy(&self) -> bool {
        self.returns_struct() || self.returns_list
    }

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
    Block { statements: Vec<Stmt> },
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
    /// Fills the lists in `places` that only exist for this call. Runs after `args` are worked out.
    pub before: Vec<Stmt>,
    /// The parts of `places` that stand in for variables and lists of the function that calls, with these. See
    /// `Instances::passed`.
    pub passed: Vec<(VarId, VarId)>,
    /// The name at the call.
    pub span: Span,
}

impl Call {
    /// The values that it works out.
    pub fn pieces(&self) -> Vec<Piece<'_>> {
        self.args.iter().map(Piece::from).chain(pieces_before(&self.before)).collect()
    }
}

/// The values in the statements before a value or call, which only call functions, and fill variables and lists.
fn pieces_before(statements: &[Stmt]) -> impl Iterator<Item = Piece<'_>> {
    statements.iter().flat_map(|statement| match statement {
        Stmt::Call(call) => vec![Piece::Call(call)],
        Stmt::Add(_, value) => vec![Piece::from(value)],
        Stmt::Store(stored) => {
            let sources = stored.iter().flat_map(|stored| match &stored.value {
                Source::Value(value) => vec![Piece::from(value)],
                Source::Items(items) => items.iter().map(Piece::from).collect(),
                Source::List(lists) => vec![Piece::Lists(lists)],
            });
            sources.collect()
        }
        other => unreachable!("not before a value: {other:?}"),
    })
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
    /// A value that needs these statements to run first. They only call functions and fill lists.
    After(Vec<Stmt>, Box<StructValue>),
    /// The first one if the condition holds, or else the second one. Only that one is worked out.
    Choose(Box<Expr>, Box<StructValue>, Box<StructValue>),
}

/// Something with a value, to look into expressions and structs the same way.
#[derive(Debug, Clone, Copy)]
pub enum Piece<'a> {
    One(&'a Expr),
    Struct(&'a StructValue),
    /// A call that leaves lists behind.
    Call(&'a Call),
    /// Lists that are copied.
    Lists(&'a [VarId]),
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
                Expr::Call(call) => call.pieces(),
                Expr::Hook(hook) => hook.slots.iter().map(|slot| Piece::One(&slot.value)).collect(),
                Expr::Negate(value)
                | Expr::Not(value)
                | Expr::Item(_, value)
                | Expr::RowLength(_, value)
                | Expr::IsNum(value)
                | Expr::PlaceInAlphabet(value)
                | Expr::Letter(_, value) => vec![Piece::One(value)],
                Expr::Contains(_, value, _) | Expr::IndexOf(_, value, _) => vec![Piece::from(&**value)],
                Expr::Binary(_, left, right) | Expr::Join(left, right) | Expr::SameText(left, right) => {
                    vec![Piece::One(left), Piece::One(right)]
                }
                Expr::SameStruct(left, right, _) => vec![Piece::Struct(left), Piece::Struct(right)],
                Expr::Part(value, _) | Expr::StructText(value, _) => vec![Piece::Struct(value)],
                Expr::Cell(_, row, column) => vec![Piece::One(row), Piece::One(column)],
                Expr::After(statements, value) => {
                    pieces_before(statements).chain([Piece::One(value)]).collect()
                }
                Expr::Choose(condition, yes, no) => {
                    vec![Piece::One(condition), Piece::One(yes), Piece::One(no)]
                }
            },
            Piece::Struct(value) => match value {
                StructValue::Variables(_) | StructValue::Params(_) => Vec::new(),
                StructValue::Item(_, index) => vec![Piece::One(index)],
                StructValue::New(fields, _) => fields.iter().map(Piece::from).collect(),
                StructValue::Call(call) => call.pieces(),
                StructValue::Part(value, _) => vec![Piece::Struct(value)],
                StructValue::After(statements, value) => {
                    pieces_before(statements).chain([Piece::Struct(value)]).collect()
                }
                StructValue::Choose(condition, yes, no) => {
                    vec![Piece::One(condition), Piece::Struct(yes), Piece::Struct(no)]
                }
            },
            Piece::Call(call) => call.pieces(),
            Piece::Lists(_) => Vec::new(),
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
    /// Adds a line to what the project has printed.
    Print(Expr),
    /// Reports a mistake here, and stops the project. Without a text, that is what the script says here.
    Fail(Option<Expr>, Span),
    /// Where the next statement is. Only there if the project looks for mistakes while it runs.
    At(Span),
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
    /// Runs these a number of times. Nothing in here can leave the loop.
    Repeat(Expr, Vec<Stmt>),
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
    /// The index of an item of a row in the lists that hold all rows of a list of lists, or -1. Row and column. The list is
    /// the one that says where each row ends.
    Cell(VarId, Box<Expr>, Box<Expr>),
    /// How many items a row has.
    RowLength(VarId, Box<Expr>),
    /// A value that needs these statements to run first. They only call functions and fill lists.
    After(Vec<Stmt>, Box<Expr>),
    /// The first value if the condition holds, or else the second one. Only that one is worked out.
    Choose(Box<Expr>, Box<Expr>, Box<Expr>),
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
/// stage shares, and is missing for the stage itself. `sprites` are all sprites of the project. `has_places` says whether to
/// add a `Stmt::At` in front of each statement.
pub fn check(
    items: &[ast::Item],
    library: &[ast::Item],
    stage: Option<&Shared>,
    sprites: &Sprites,
    has_places: bool,
) -> Result<Script> {
    if let Some(ast::Item::Import(path)) = items.iter().find(|item| matches!(item, ast::Item::Import(_))) {
        return fail(path.span, "only the scripts of a project can import files");
    }
    let items = &labels::in_order(items, library, stage)?;
    let mut declared: BTreeMap<String, Vec<Declaration>> = BTreeMap::new();
    let mut top_level_names = BTreeSet::new();
    for declaration in
        items.iter().filter_map(homes::own).chain(stage.map(homes::private_of_stage).unwrap_or_default())
    {
        if declaration.is_shared_variable() {
            top_level_names.insert(declaration.name.clone());
        }
        declared.entry(declaration.name.clone()).or_default().push(declaration);
    }
    let mut checker = Checker {
        structs: Vec::new(),
        shared_structs: 0,
        enums: Vec::new(),
        shared_enums: 0,
        type_names: Vec::new(),
        generics: Vec::new(),
        variables: Vec::new(),
        bindings: Vec::new(),
        visible: Vec::new(),
        functions: Vec::new(),
        signatures: Vec::new(),
        sites: Vec::new(),
        copied_rows: Vec::new(),
        copied_items: Vec::new(),
        changed_items: Vec::new(),
        loops: Vec::new(),
        statement_call: None,
        statement_calls: BTreeSet::new(),
        current: None,
        event: None,
        declared,
        home: Home::default(),
        top_level_names,
        is_hoisting: false,
        in_library: true,
        from_stage: false,
        is_stage: stage.is_none(),
        calls: BTreeSet::new(),
        pauses: false,
        needs_refresh: None,
        before: Vec::new(),
        temporaries: 0,
        sent: Vec::new(),
        received: Vec::new(),
        names: Vec::new(),
        created: BTreeSet::new(),
        initial: Vec::new(),
        sprites,
        clone_values: Vec::new(),
        kept_clone_values: Vec::new(),
        plain_clones: BTreeSet::new(),
        enum_lists: Vec::new(),
        constants: BTreeMap::new(),
        is_in_advance: false,
        warnings: Vec::new(),
        item_uses: Vec::new(),
        displays: Vec::new(),
        has_places,
    };
    for item in library {
        match item {
            ast::Item::Function(function) => {
                let id = checker.declare_function(function).expect("the library is valid");
                checker.define_function(function, id).expect("the library is valid");
            }
            _ => unreachable!("the library only has functions"),
        }
    }
    checker.in_library = false;
    // After the library, which must not see them.
    if let Some(stage) = stage {
        checker.structs = stage.structs.clone();
        checker.structs.iter_mut().for_each(|structure| structure.home = structure.home.of_stage());
        checker.shared_structs = stage.structs.len();
        checker.enums = stage.enums.clone();
        checker.enums.iter_mut().for_each(|enumeration| enumeration.home = enumeration.home.of_stage());
        checker.shared_enums = stage.enums.len();
        (0..stage.enums.len()).for_each(|index| checker.create_enum_list(index));
        checker.from_stage = true;
        let mut functions = Vec::new();
        for item in &stage.items {
            checker.home = item.home().of_stage();
            match item {
                SharedItem::Variable(SharedVariable {
                    name,
                    shown,
                    ty,
                    is_list,
                    kept,
                    is_constant,
                    values,
                    ..
                }) => {
                    let parts = checker.declare_as(name, shown, *ty, *is_list, Scope::Stage);
                    parts.iter().for_each(|id| checker.variables[id.0].kept = *kept);
                    if *is_constant {
                        checker.mark_constant();
                        checker.constants.extend(parts.into_iter().zip(values.iter().cloned()));
                    }
                }
                SharedItem::Constant(name, ty, value, _) => {
                    checker.declare_constant(name, *ty, value.clone(), Scope::Stage);
                }
                SharedItem::Function(function) if !function.types.is_empty() => {
                    checker.declare_generic(function).expect("it is valid in the stage's script");
                }
                SharedItem::Function(function) => {
                    let id = checker.declare_function(function).expect("it is valid in the stage's script");
                    functions.push((function, id, checker.visible.len()));
                }
            }
        }
        checker.create_sprite_types()?;
        for (function, id, visible) in functions {
            checker.home = function.home.of_stage();
            checker
                .seeing(visible, |checker| checker.define_function(function, id))
                .expect("it is valid in the stage's script");
        }
        checker.from_stage = false;
        // The stage's own script has these too.
        checker.sent.clear();
    }
    let mut shared = Vec::new();
    // The rest of the script can use these wherever they are declared.
    checker.is_hoisting = true;
    for item in items {
        if let ast::Item::Enum(enumeration) = item {
            checker.home = enumeration.home;
            checker.enumeration(enumeration)?;
        }
    }
    for item in items {
        match item {
            ast::Item::Struct(structure) => {
                checker.home = structure.home;
                checker.structure(structure)?;
            }
            ast::Item::Statement(statement, home)
                if matches!(statement.kind, ast::StmtKind::Constant { .. }) =>
            {
                checker.home = *home;
                checker.statement(statement, &mut Vec::new())?;
                let binding = checker.bindings.last().expect("it was just declared");
                shared.push(match &binding.constant {
                    Some(value) => {
                        SharedItem::Constant(binding.name.clone(), binding.ty, value.clone(), *home)
                    }
                    None => SharedItem::Variable(checker.shared_variable()),
                });
            }
            _ => {}
        }
    }
    checker.is_hoisting = false;
    if checker.is_stage {
        checker.create_sprite_types()?;
    }
    // Whatever creates a clone can come before `on cloned`.
    let mut cloned = items.iter().filter_map(|item| match item {
        ast::Item::Event(event) if event.name.text == "cloned" && !event.params.is_empty() => Some(event),
        _ => None,
    });
    if let Some(event) = cloned.next().filter(|_| !checker.is_stage) {
        checker.home = event.home;
        checker.declare_clone_values(event, cloned.next().is_some())?;
    }
    let mut initial = Vec::new();
    let mut functions = Vec::new();
    let mut scripts = Vec::new();
    for item in items {
        match item {
            ast::Item::Function(function) if !function.types.is_empty() => {
                checker.home = function.home;
                checker.declare_generic(function)?;
                shared.push(SharedItem::Function(function.clone()));
            }
            ast::Item::Function(function) => {
                checker.home = function.home;
                functions.push(checker.declare_function(function)?);
                scripts.push((item, checker.visible.len()));
                shared.push(SharedItem::Function(function.clone()));
            }
            ast::Item::Event(_) => scripts.push((item, checker.visible.len())),
            ast::Item::Statement(statement, home)
                if !matches!(statement.kind, ast::StmtKind::Constant { .. }) =>
            {
                checker.home = *home;
                initial.extend(checker.top_level(statement)?);
                shared.push(SharedItem::Variable(checker.shared_variable()));
            }
            _ => {}
        }
    }
    // Only now, because functions can call ones that are declared after them. They still only see the variables that are
    // declared before them.
    let mut events = Vec::new();
    let mut functions = functions.into_iter();
    for (item, visible) in scripts {
        checker.seeing(visible, |checker| {
            match item {
                ast::Item::Function(function) => {
                    checker.home = function.home;
                    checker.define_function(function, functions.next().expect("it was declared"))?;
                }
                ast::Item::Event(event) => {
                    checker.home = event.home;
                    events.push(checker.event(event, events.len())?);
                }
                _ => unreachable!("only these have statements"),
            }
            Ok(())
        })?;
    }
    initial.append(&mut checker.initial);
    checker.finish()?;
    checker.mark_used(&events);
    let used_structs = checker.used_structs();
    let name = |(index, structure): (usize, &Struct)| (index, structure.name.clone(), structure.span);
    let is_written = |structure: &Struct| {
        structure.grid.is_none() && structure.table.is_none() && structure.version.is_none()
    };
    let named = checker.structs.iter().enumerate().filter(|(_, structure)| is_written(structure));
    let (from_stage, own): (Vec<_>, Vec<_>) =
        named.map(name).partition(|(index, ..)| *index < checker.shared_structs);
    let own = own.into_iter().filter(|(index, ..)| !used_structs.contains(index));
    let unused_structs = own.map(|(_, name, span)| (name, span)).collect();
    let from_stage = from_stage.into_iter().filter(|(index, ..)| used_structs.contains(index));
    let structs_from_stage = from_stage.map(|(_, name, _)| name).collect();
    let uncalled = checker.uncalled_generics();
    let clone_values = checker.clone_values.iter().map(|(ty, _)| checker.type_name(*ty)).collect();
    let Checker {
        structs,
        enums,
        mut variables,
        mut functions,
        sent,
        received,
        names,
        statement_calls,
        warnings,
        item_uses,
        displays,
        ..
    } = checker;
    order::arrange(&mut functions, &mut variables, &mut events);
    let shared = Shared { structs, enums, items: shared };
    Ok(Script {
        variables,
        functions,
        initial,
        events,
        sent,
        received,
        names,
        clone_values,
        shared,
        uncalled,
        unused_structs,
        warnings,
        item_uses,
        displays,
        structs_from_stage,
        statement_calls,
    })
}

struct Checker<'a> {
    structs: Vec<Struct>,
    /// How many of them are the stage's, which come first.
    shared_structs: usize,
    enums: Vec<Enum>,
    shared_enums: usize,
    /// What names such as `T` stand for in the current function, if it is for every type.
    type_names: Vec<(String, Ty)>,
    generics: Vec<Generic>,
    variables: Vec<Variable>,
    /// Everything declared so far, also in blocks that have ended.
    bindings: Vec<Binding>,
    /// The positions of the ones that exist at this point. Later ones hide earlier ones with the same name.
    visible: Vec<usize>,
    functions: Vec<Function>,
    /// For each function, what is only needed to check it.
    signatures: Vec<Signature>,
    /// The calls so far.
    sites: Vec<Site>,
    /// The rows of lists of lists that functions get a copy of: the function, which of its places, and where the row is.
    copied_rows: Vec<(FunctionId, usize, Span)>,
    /// Items with lists in them that the current statement has copied.
    copied_items: Vec<CopiedItem>,
    /// The ones that go back to their list after the call.
    changed_items: Vec<CopiedItem>,
    /// Where the name in the call is that is the current statement.
    statement_call: Option<usize>,
    /// Where the calls are that are statements, so that nothing uses what they return.
    statement_calls: BTreeSet<usize>,
    /// The loops around the current statement, from the outside in.
    loops: Vec<Loop>,
    current: Option<Current>,
    /// The position of the `on` block being checked.
    event: Option<usize>,
    /// Everything outside every function and `on` block by name, also if it comes further down. For a sprite, also what
    /// is private in the files of the stage.
    declared: BTreeMap<String, Vec<Declaration<'a>>>,
    /// The one of the item being checked.
    home: Home,
    /// The names in Scratch of the variables outside every function and `on` block, and what these cannot use.
    top_level_names: BTreeSet<String>,
    /// Whether the structs and constants are being checked, which come before everything else.
    is_hoisting: bool,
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
    /// What has to run before the current statement.
    before: Vec<Stmt>,
    /// How many lists the current statement has that only exist for it.
    temporaries: usize,
    sent: Vec<MessageUse>,
    received: Vec<MessageUse>,
    names: Vec<NameUse>,
    /// The structs that something creates, by position.
    created: BTreeSet<usize>,
    /// What the lists of constants have in them.
    initial: Vec<(VarId, Initial)>,
    /// What clones of the sprite get: the type of each value, and the variables that bring it. A clone starts with a copy
    /// of these, so the next one does not change what it gets.
    clone_values: Vec<(Ty, Vec<VarId>)>,
    /// Where a clone keeps its own values while it creates another one. Only for several `on cloned` blocks, because all
    /// others have read them already.
    kept_clone_values: Vec<Vec<VarId>>,
    /// The functions of the stage that create a clone without values.
    plain_clones: BTreeSet<usize>,
    /// The lists with the values of enums that something goes through or looks into, by position.
    enum_lists: Vec<VarId>,
    /// What is in the variables and lists of constants.
    constants: BTreeMap<VarId, Initial>,
    /// Whether this checks something that is worked out before anything runs.
    is_in_advance: bool,
    warnings: Vec<Warning>,
    item_uses: Vec<ItemUse>,
    displays: Vec<DisplayUse>,
    sprites: &'a Sprites,
    /// Whether to add a `Stmt::At` in front of each statement.
    has_places: bool,
}

/// The function being checked.
struct Current {
    id: FunctionId,
    name: String,
    params: Vec<Param>,
    returns: Option<Ty>,
    returns_list: bool,
    is_binding: bool,
    no_refresh: bool,
    sprite_only: Option<String>,
}

struct Signature {
    params: Vec<Param>,
    /// The positions of its lists and `ref` parameters among the bindings.
    places: Vec<usize>,
}

/// A call to a function.
struct Site {
    /// Missing in an `on` block.
    caller: Option<FunctionId>,
    function: FunctionId,
    places: Vec<Place>,
    span: Span,
}

#[derive(Clone)]
struct Param {
    name: String,
    ty: Ty,
    /// The position of its first value among the parameters in Scratch.
    start: usize,
}

/// A loop around the current statement.
struct Loop {
    label: Option<String>,
    /// What a `break` and a `continue` in a loop inside this one set, if they are about this one.
    leaves: Option<VarId>,
    goes_on: Option<VarId>,
    /// The ones that this loop has to check at its end, because it is between the jump and the loop that it is about.
    crossed: BTreeSet<Crossed>,
}

/// A jump that goes past a loop.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Crossed {
    /// The position of the loop that it is about.
    target: usize,
    /// Whether it is a `break`.
    is_break: bool,
    flag: VarId,
}

/// What a call refers to. A few calls to library functions turn into a hook too.
enum Callee {
    Function(Call),
    Hook(Hook),
}

/// The variables or lists that hold a list, or a struct with lists in it.
struct Held {
    ids: Vec<VarId>,
    /// For a list, the type of its items.
    ty: Ty,
    is_list: bool,
}

/// What each part of something with lists in it becomes, by position.
type Parts = Vec<(Range<usize>, Source)>;

/// What a function that changes a list of lists gets besides that.
enum RowArg {
    Value(Operand),
    List(Vec<VarId>),
}

impl Checker<'_> {
    fn structure(&mut self, structure: &ast::Struct) -> Result<()> {
        let name = &structure.name;
        check_reserved(name, &["__"])?;
        // `Name(...)` always creates the struct, so it would hide every function with that name, and one of the stage
        // would do that in every sprite.
        let is_built_in = BUILT_IN.contains(&name.text.as_str())
            || [WAIT_UNTIL, SHOW, HIDE, PRINT, ASSERT].contains(&name.text.as_str())
            || self.functions.iter().any(|function| function.in_library && function.name == name.text)
            || LIST_FUNCTIONS.iter().any(|(function, _)| *function == name.text);
        if is_built_in {
            return fail(
                name.span,
                format!("`{}` is built in, so a struct cannot have that name", name.text),
            );
        }
        let mut structs = self.structs.iter().enumerate();
        if let Some((index, other)) =
            structs.find(|(_, other)| other.name == name.text && other.home.clashes(self.home))
        {
            let is_shared = index < self.shared_structs;
            let hint = if is_shared { SHARED_BY_STAGE } else { self.other_file_hint(other.home) };
            return fail(name.span, format!("struct `{}` already exists{hint}", name.text));
        }
        if self.enums.iter().any(|other| other.name == name.text && other.home.clashes(self.home)) {
            return fail(name.span, format!("there is an enum `{}` already", name.text));
        }
        let from_stage = self.functions.iter().filter(|function| function.from_stage);
        if from_stage.into_iter().any(|other| other.name == name.text && other.home.clashes(self.home)) {
            return fail(name.span, format!("there is a function `{}`{SHARED_BY_STAGE}", name.text));
        }
        if self.clashes(&name.text, Kind::Function) {
            let message =
                format!("there is a function `{0}`, but `{0}(...)` also has to create the struct", name.text);
            return fail(name.span, message);
        }
        for (index, field) in structure.fields.iter().enumerate() {
            check_reserved(&field.name, &["__"])?;
            if structure.fields[..index].iter().any(|other| other.name.text == field.name.text) {
                return fail(field.name.span, format!("field `{}` already exists", field.name.text));
            }
            for ty in field.ty.names() {
                if ty.text == name.text {
                    return fail(ty.span, format!("a `{0}` cannot have another `{0}` in it", name.text));
                }
                if self.find_struct(&ty.text).is_none() && self.will_contain(&ty.text, &name.text) {
                    // Moving one of them above the other would not help.
                    let message = format!(
                        "a `{0}` cannot have a `{1}` in it, because a `{1}` has a `{0}` in it",
                        name.text, ty.text
                    );
                    return fail(ty.span, message);
                }
            }
        }
        if !structure.types.is_empty() {
            return self.declare_template(structure);
        }
        let created = self.created.clone();
        let (fields, parts) = self.checked_fields(structure)?;
        // What the defaults create is only needed if something uses this struct.
        self.created = created;
        let (name, span) = (name.text.clone(), name.span);
        self.structs.push(Struct { name, home: self.home, span, fields, parts, ..Struct::default() });
        Ok(())
    }

    /// The fields of a struct, and what is in it.
    fn checked_fields(&mut self, structure: &ast::Struct) -> Result<(Vec<Field>, Vec<Part>)> {
        let mut fields: Vec<Field> = Vec::new();
        let mut parts = Vec::new();
        for field in &structure.fields {
            let (ty, is_list) = self.written_type(&field.ty, field.is_list, field.name.span)?;
            parts.extend(self.parts(&format!(".{}", field.name.text), ty, is_list));
            if parts.len() > MAX_STRUCT_SIZE {
                let message = format!(
                    "this struct is too large: with the structs in it, it can have at most {MAX_STRUCT_SIZE} values"
                );
                return fail(field.name.span, message);
            }
            let mut default = None;
            if let Some(value) = &field.default {
                default = Some(self.field_start(field, value, ty, is_list)?);
            }
            let name = field.name.text.clone();
            fields.push(Field { name, ty, is_list, default });
        }
        Ok((fields, parts))
    }

    /// Checks what a field starts from. If a function is needed for that, this gives the result instead.
    fn field_start(
        &mut self,
        field: &ast::Field,
        value: &ast::Expr,
        ty: Ty,
        is_list: bool,
    ) -> Result<ast::Expr> {
        self.note_new(value, Some((ty, is_list)))?;
        let (before, stored) = self.in_advance(|checker| {
            let mut stored = Vec::new();
            if is_list {
                checker.store_list(value, ty, 0, &mut stored)?;
            } else if checker.has_lists(ty) {
                checker.store(value, ty, 0, &mut stored)?;
            } else {
                let checked = checker.declared_value(&field.name, ty, value)?;
                stored.push((0..checker.types(ty).len(), Source::Value(checked)));
            }
            Ok(stored)
        })?;
        // Nothing else knows what `T` is in there, or which version of a struct a call creates.
        let is_plain = self.type_names.is_empty() && !has_call(value);
        if is_plain && before.is_empty() && stored.iter().all(|(_, source)| source.is_known()) {
            return Ok(value.clone());
        }
        let known = self.known_parts(&before, stored);
        let known = known.map(|parts| self.written_out(ty, is_list, &mut parts.into(), value.span));
        let unknown = match known {
            Ok(value) => return Ok(value),
            Err(unknown) => unknown,
        };
        let example = if field.is_list { "`[]` or `[1, 2]`" } else { "0 or \"\"" };
        let later = format!(
            "a field has to start from a value that is known before anything runs, such as {example}"
        );
        fail(value.span, unknown.message(&later))
    }

    fn enumeration(&mut self, enumeration: &ast::Enum) -> Result<()> {
        let ast::Enum { name, values, .. } = enumeration;
        check_reserved(name, &["__"])?;
        let mut enums = self.enums.iter().enumerate();
        if let Some((index, other)) =
            enums.find(|(_, other)| other.name == name.text && other.home.clashes(self.home))
        {
            let is_shared = index < self.shared_enums;
            let hint = if is_shared { SHARED_BY_STAGE } else { self.other_file_hint(other.home) };
            return fail(name.span, format!("enum `{}` already exists{hint}", name.text));
        }
        if self.structs.iter().any(|other| other.name == name.text && other.home.clashes(self.home)) {
            return fail(name.span, format!("there is a struct `{}`{SHARED_BY_STAGE}", name.text));
        }
        for (index, value) in values.iter().enumerate() {
            let same = |other: &&ast::Name| other.text.to_lowercase() == value.text.to_lowercase();
            match values[..index].iter().find(same) {
                Some(other) if other.text == value.text => {
                    return fail(value.span, format!("`{}` already has a `{}`", name.text, value.text));
                }
                Some(other) => {
                    let message = format!(
                        "`{}` already has a `{}`, and Scratch cannot tell upper and lower case apart",
                        name.text, other.text
                    );
                    return fail(value.span, message);
                }
                None => {}
            }
        }
        let values = values.iter().map(|value| value.text.clone()).collect();
        self.enums.push(Enum { name: name.text.clone(), home: self.home, values });
        self.create_enum_list(self.enums.len() - 1);
        Ok(())
    }

    /// Whether a struct that is declared further down has `other` in it, directly or in one of its structs.
    fn will_contain(&self, name: &str, other: &str) -> bool {
        let find = |file, name| {
            let declaration = self.declaration_for(file, name, Kind::Struct)?;
            declaration.structure
        };
        // The current one, which is the only one that is not known yet and that these can lead back to.
        let Some(other) = find(self.file(), other) else { return false };
        let mut waiting: Vec<&ast::Struct> = find(self.file(), name).into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(structure) = waiting.pop() {
            if structure.name.span == other.name.span {
                return true;
            }
            if seen.insert(structure.name.span.start) {
                let types = structure.fields.iter().flat_map(|field| field.ty.names());
                waiting.extend(types.filter_map(|ty| find(structure.home.file, &ty.text)));
            }
        }
        false
    }

    /// The type with this name.
    fn resolve(&mut self, name: &ast::TypeName) -> Result<Ty> {
        let name = match name {
            ast::TypeName::Plain(ty) => return Ok(Ty::One(*ty)),
            ast::TypeName::Named(name) => name,
            ast::TypeName::Of(name, types) => return self.version_type(name, types),
            ast::TypeName::Grid(row) => {
                let item = self.resolve(row)?;
                self.check_items(item, row.span().unwrap_or(Span { start: 0, end: 0 }))?;
                return Ok(self.grid_type(item));
            }
        };
        if let Some((_, ty)) = self.type_names.iter().find(|(other, _)| *other == name.text) {
            return Ok(*ty);
        }
        if let Some(index) = self.find_enum(&name.text) {
            return Ok(Ty::Enum(index));
        }
        match self.find_struct(&name.text) {
            Some(index) if self.is_template(index) => self.needs_types(name, index),
            Some(index) => Ok(Ty::Struct(index)),
            None if self.declares(&name.text, Kind::Struct) => fail(name.span, declared_later(&name.text)),
            None if self.is_private_elsewhere(&name.text, &[Kind::Struct, Kind::Enum]) => {
                fail(name.span, only_elsewhere(&name.text))
            }
            None if name.text == "private" => fail(
                name.span,
                "`private` needs a declaration after it, as in `private num best = 0;` or `private fn f() { }`",
            ),
            // Without a type behind it, the word itself looks like one.
            None if [Kept::Keep, Kept::Cloud].iter().any(|kept| kept.to_string() == name.text) => fail(
                name.span,
                format!("`{0}` needs `let` or a type after it, as in `{0} num best = 0;`", name.text),
            ),
            None => {
                let message = format!(
                    "there is no type `{}`; the types are `num`, `str`, `bool` and the structs and enums of the script",
                    name.text
                );
                fail(name.span, message)
            }
        }
    }

    /// The type of a list of lists of these.
    fn grid_type(&mut self, item: Ty) -> Ty {
        let known = self.structs.iter().position(|structure| structure.grid == Some(item));
        let index = known.unwrap_or_else(|| {
            let field = |name: &str, ty| Field { name: name.into(), ty, is_list: true, default: None };
            let mut parts = self.parts("", item, true);
            parts.push(Part { path: " row ends".into(), ty: Type::Num, is_list: true });
            self.structs.push(Struct {
                name: format!("{}[][]", self.type_name(item)),
                home: Home::default(),
                span: Span { start: 0, end: 0 },
                fields: vec![field("items", item), field("row ends", Ty::One(Type::Num))],
                parts,
                grid: Some(item),
                ..Struct::default()
            });
            self.structs.len() - 1
        });
        Ty::Struct(index)
    }

    /// If this is the type of a list of lists, the one of the items in those.
    fn grid_item(&self, ty: Ty) -> Option<Ty> {
        match ty {
            Ty::Struct(index) => self.structs[index].grid,
            _ => None,
        }
    }

    fn type_name(&self, ty: Ty) -> String {
        match ty {
            Ty::One(ty) => ty.to_string(),
            Ty::Struct(index) => self.structs[index].name.clone(),
            Ty::Enum(index) => self.enums[index].name.clone(),
        }
    }

    /// What something with this name and type consists of. If it is a list, `ty` is that of its items.
    fn parts(&self, name: &str, ty: Ty, is_list: bool) -> Vec<Part> {
        match ty {
            Ty::One(ty) => vec![Part { path: name.into(), ty, is_list }],
            Ty::Enum(_) => vec![Part { path: name.into(), ty: Type::Str, is_list }],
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
            Ty::Enum(_) => vec![Type::Str],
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
        if self.is_list_type(ty) {
            return fail(span, "a list can have lists in it, but those cannot have lists in them");
        }
        if self.has_lists(ty) {
            let message = format!(
                "the lists in a list cannot have items with lists in them, and a `{}` has one",
                self.type_name(ty)
            );
            return fail(span, message);
        }
        Ok(())
    }

    /// Where a field is among the parts of a struct, and what it is.
    fn field(&self, ty: Ty, field: &ast::Name) -> Result<(Range<usize>, &Field)> {
        let is_column = field.text.starts_with(' ');
        let table = self.table_item(ty).and(if let Ty::Struct(index) = ty { Some(index) } else { None });
        if let Some(index) = table.filter(|_| !is_column) {
            let message = format!(
                "a `{}` is a list, so the number of the item comes first, as in `[0].{}`",
                self.structs[index].name, field.text
            );
            return fail(field.span, message);
        }
        let Some(index) = table.or_else(|| self.struct_index(ty)) else {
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

    /// The position of a struct that the script knows as one, which a list is not.
    fn struct_index(&self, ty: Ty) -> Option<usize> {
        match ty {
            Ty::Struct(index) if !self.is_list_type(ty) => Some(index),
            _ => None,
        }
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
        let Some(Binding { ty, is_list, parts, .. }) = self.find_variable(&path.name.text) else {
            // The name of an enum is the one of a list with all of its values.
            let index = self.enum_named(&path.name.text).filter(|_| path.fields.is_empty())?;
            return Some(ListAt { lists: vec![self.enum_lists[index]], ty: Ty::Enum(index), used: 0 });
        };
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

    /// The list of lists that a path leads to or through, if there is one, and how many fields of the path lead to it.
    fn grid_at(&self, path: &ast::Path) -> Option<(Grid, usize)> {
        if self.find_param(&path.name.text).is_some() {
            return None;
        }
        let Binding { ty, is_list: false, parts, .. } = self.find_variable(&path.name.text)? else {
            return None;
        };
        let (mut ty, mut start) = (*ty, 0);
        for used in 0..=path.fields.len() {
            if let Some(item) = self.grid_item(ty) {
                return Some((split_grid(item, &parts[start..start + self.types(ty).len()]), used));
            }
            let (range, field) = self.field(ty, path.fields.get(used)?).ok()?;
            if field.is_list {
                return None;
            }
            (ty, start) = (field.ty, start + range.start);
        }
        None
    }

    /// The type that a value seems to have, and whether it is a list of these, without checking it. Only for what can
    /// have lists in it.
    fn shape(&self, expr: &ast::Expr) -> Option<(Ty, bool)> {
        match &expr.kind {
            ast::ExprKind::Variable(name) => match self.find_param(name) {
                Some(param) => Some((param.ty, false)),
                None => match self.find_variable(name) {
                    Some(binding) => Some((binding.ty, binding.is_list)),
                    None => self.enum_named(name).map(|index| (Ty::Enum(index), true)),
                },
            },
            ast::ExprKind::Field { object, field } => {
                let (ty, _) = self.shape(object).filter(|(_, is_list)| !is_list)?;
                self.field(ty, field).ok().map(|(_, field)| (field.ty, field.is_list))
            }
            ast::ExprKind::Item { list, .. } => match self.shape(list)? {
                (ty, true) => Some((ty, false)),
                (ty, false) => match self.table_item(ty) {
                    Some(item) => Some((item, false)),
                    None => self.grid_item(ty).map(|item| (item, true)),
                },
            },
            ast::ExprKind::Call(call) => {
                if self.find_struct(&call.name.text).is_some() {
                    return self.struct_of(call).map(|index| (Ty::Struct(index), false));
                }
                if let Some(index) = self.enum_called(call) {
                    return Some((Ty::Enum(index), false));
                }
                if self.is_list_call(call) {
                    return None;
                }
                // Calls can be in each other, so this looks at each value only once.
                let guessed = OnceCell::new();
                let args = || guessed.get_or_init(|| self.guess_all(&call.args));
                if call.name.text == SLICE
                    && let Some(list) = args().first().copied().flatten()
                    && list.1
                    && !self.has_own_for(SLICE, list)
                {
                    return Some(list);
                }
                // There may not be a version of these for this type yet.
                let name = call.name.text.as_str();
                if ["pop", "random_item", "join", IS_EMPTY].contains(&name)
                    && let Some(list @ (item, true)) = args().first().copied().flatten()
                    && !self.has_own_for(name, list)
                {
                    return Some(match name {
                        "join" => (Ty::One(Type::Str), false),
                        IS_EMPTY => (Ty::One(Type::Bool), false),
                        _ => (item, false),
                    });
                }
                let fits = |function: &&Function| {
                    function.name == call.name.text
                        && self.can_see(function)
                        && function.types.len() >= call.args.len()
                };
                let is_meant = |function: &Function| {
                    function.is_own()
                        && function
                            .types
                            .iter()
                            .zip(args())
                            .all(|(taken, arg)| *arg == Some((taken.ty, taken.is_list())))
                };
                if !self.functions.iter().filter(fits).any(is_meant)
                    && self.is_generic(name)
                    && let Some(found) = self.generic_shape(call, args())
                {
                    return Some(found);
                }
                // Functions of the script hide the ones of the library.
                let is_hidden = self.functions.iter().filter(fits).any(|function| !function.in_library);
                let functions = self.functions.iter().rev().filter(fits);
                let functions = functions.filter(|function| !is_hidden || !function.in_library);
                // A private one comes before the ones of other files.
                let has_private = self.functions.iter().filter(fits).any(|function| function.home.is_private);
                let functions = functions.filter(|function| !has_private || function.home.is_private);
                let functions: Vec<&Function> = functions.collect();
                if let Some(meant) = functions.iter().find(|function| is_meant(function)) {
                    return meant.returns.map(|ty| (ty, meant.returns_list));
                }
                let returned = functions
                    .iter()
                    .filter_map(|function| function.returns.map(|ty| (ty, function.returns_list)));
                let returned: Vec<(Ty, bool)> = returned.collect();
                let with_lists = returned.iter().find(|(ty, is_list)| *is_list || self.has_lists(*ty));
                with_lists.or(returned.first()).copied()
            }
            ast::ExprKind::Choose { yes, .. } => {
                self.shape(yes).filter(|(ty, is_list)| !is_list && !self.has_lists(*ty))
            }
            ast::ExprKind::Switch { cases, .. } => {
                self.shape(&cases[0].value).filter(|(ty, is_list)| !is_list && !self.has_lists(*ty))
            }
            _ => None,
        }
    }

    /// Whether the script or the stage has a function with this name that takes such a list first.
    fn has_own_for(&self, name: &str, (ty, is_list): (Ty, bool)) -> bool {
        let is_first = |taken: &Taken| (taken.ty, taken.is_list()) == (ty, is_list);
        self.takes_any_list(name, 0)
            || self.functions.iter().any(|function| {
                !function.in_library
                    && function.name == name
                    && self.can_see(function)
                    && function.types.first().is_some_and(is_first)
            })
    }

    /// Whether this is a list, or a list of lists.
    fn looks_like_list(&self, expr: &ast::Expr) -> bool {
        matches!(expr.kind, ast::ExprKind::List(_))
            || self.shape(expr).is_some_and(|(ty, is_list)| is_list || self.is_list_type(ty))
    }

    fn looks_like_grid(&self, expr: &ast::Expr) -> bool {
        self.shape(expr).is_some_and(|(ty, is_list)| !is_list && self.grid_item(ty).is_some())
    }

    /// How to create this struct, as in `Point(x, y)`.
    fn example(&self, index: usize) -> String {
        let Struct { fields, template, .. } = &self.structs[index];
        let declared = template.iter().flat_map(|template| &template.fields);
        let declared = declared.map(|field| field.name.text.as_str());
        let fields: Vec<&str> = fields.iter().map(|field| field.name.as_str()).chain(declared).collect();
        format!("{}({})", self.short_name(index), fields.join(", "))
    }

    /// A struct as text, written like it is in a script.
    fn struct_text(&self, value: StructValue, ty: Ty, span: Span) -> Result<Expr> {
        if self.is_list_type(ty) {
            return fail(span, "a list with lists in it cannot be turned into text; go through its items");
        }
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

    /// A value of any type as text, as `say(...)` shows it.
    fn as_text(&mut self, value: &ast::Expr) -> Result<Expr> {
        if self.looks_like_list(value) {
            return self.list_text(value);
        }
        Ok(match self.value(value)? {
            (Operand::Struct(checked), ty) => self.struct_text(checked, ty, value.span)?,
            // Every Scratch value can be used as text already.
            (Operand::One(checked), _) => checked,
        })
    }

    /// A list as text, as in `[1, 2]`.
    fn list_text(&mut self, list: &ast::Expr) -> Result<Expr> {
        let (before, held) = self.capture(|checker| checker.held(list, None))?;
        if !held.is_list {
            return self.struct_text(StructValue::Variables(held.ids), held.ty, list.span);
        }
        // The editor shows its name with spaces, which no function of a script has.
        let function = self.version(GENERIC, "list_as_text", "list as text", held.ty);
        let places = vec![Place { parts: held.ids, is_item: false, position: 0 }];
        self.pauses = true;
        self.calls.insert(function.0);
        let caller = self.current.as_ref().map(|current| current.id);
        self.sites.push(Site { caller, function, places: places.clone(), span: list.span });
        let (args, passed) = (Vec::new(), Vec::new());
        Ok(Expr::Call(Call { function, args, places, before, passed, span: list.span }))
    }

    /// What is in front of and behind a single value of this type in a script.
    fn around(&self, ty: Ty) -> [String; 2] {
        let mut texts = vec![String::new()];
        self.add_texts(ty, &mut texts);
        <[String; 2]>::try_from(texts).expect("it is a single value")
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
            Ty::Enum(index) => {
                add(texts, &format!("{}.", self.enums[index].name));
                texts.push(String::new());
            }
            Ty::Struct(index) => {
                add(texts, &format!("{}(", self.short_name(index)));
                for (index, field) in self.structs[index].fields.iter().enumerate() {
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
                    TakenKind::Ref if self.is_list_type(taken.ty) => name,
                    TakenKind::Ref => format!("ref {name}"),
                }
            })
            .collect();
        format!("{name}({})", types.join(", "))
    }

    /// Makes a function known, so that others can call it. Its body is checked later, unless it is `[stdcall]`.
    fn declare_function(&mut self, function: &ast::Function) -> Result<FunctionId> {
        let name = &function.name;
        // The ones for lists have names that scripts cannot use.
        if !self.in_library {
            check_reserved(name, &["__"])?;
        }
        if BUILT_IN.contains(&name.text.as_str()) {
            return fail(
                name.span,
                format!("`{}` is built in, so a function cannot have that name", name.text),
            );
        }
        let is_struct = |other: &Struct| other.name == name.text && other.home.clashes(self.home);
        if !self.in_library && self.structs.iter().any(is_struct) {
            let message = format!("there is a struct `{}`{SHARED_BY_STAGE}", name.text);
            return fail(name.span, message);
        }
        let id = FunctionId(self.functions.len());
        let mut params: Vec<Param> = Vec::new();
        let mut parts = Vec::new();
        let mut types: Vec<Taken> = Vec::new();
        let mut defaults: Vec<Option<Operand>> = Vec::new();
        let mut places = Vec::new();
        let (outside, bindings) = (self.visible.len(), self.bindings.len());
        for (index, param) in function.params.iter().enumerate() {
            // Scratch keeps arguments in a JavaScript object, which treats this name specially.
            if param.name.text == "__proto__" {
                return fail(param.name.span, "a parameter cannot be called `__proto__`");
            }
            if function.params[..index].iter().any(|other| other.name.text == param.name.text) {
                return fail(param.name.span, format!("parameter `{}` already exists", param.name.text));
            }
            let name = param.name.text.clone();
            let (ty, is_list) = self.written_type(&param.ty, param.is_list, param.name.span)?;
            if function.stdcall && self.struct_index(ty).is_some() {
                let message = "a [stdcall] function cannot take a struct; give it the fields one by one";
                return fail(param.name.span, message);
            }
            let kind = match param {
                _ if is_list => TakenKind::List,
                ast::Param { is_ref: true, .. } => TakenKind::Ref,
                // Like other lists.
                _ if self.is_list_type(ty) => TakenKind::Ref,
                _ => TakenKind::Value,
            };
            types.push(Taken { ty, kind });
            defaults.push(self.default_argument(param, &function.params, ty, kind)?);
            if defaults[..index].iter().any(Option::is_some) && param.default.is_none() {
                let message = format!(
                    "`{name}` needs a value to start from too, because a call can only leave out the last values"
                );
                return fail(param.name.span, message);
            }
            if kind != TakenKind::Value {
                if function.stdcall {
                    let takes_list = is_list || self.is_list_type(ty);
                    let what = if takes_list { "take a list" } else { "change what it is given" };
                    return fail(param.name.span, format!("a [stdcall] function cannot {what}"));
                }
                if (is_list || self.is_list_type(ty))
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
                let message = format!(
                    "a `{type_name}` has a list in it, which a function cannot get a copy of; take it as \
                     `ref {type_name} {name}`"
                );
                return fail(param.name.span, message);
            }
            parts.extend(self.parts(&name, ty, false).into_iter().map(|part| (part.path, part.ty)));
            params.push(Param { name, ty, start });
        }
        self.visible.truncate(outside);
        let (mut returns, mut returns_list) = (None, false);
        if let Some(ty) = &function.returns {
            let (ty, is_list) = self.written_type(ty, function.returns_list, name.span)?;
            returns_list = is_list;
            if function.stdcall && (returns_list || matches!(ty, Ty::Struct(_))) {
                let is_struct = !returns_list && self.struct_index(ty).is_some();
                let what = if is_struct { "struct" } else { "list" };
                return fail(name.span, format!("a [stdcall] function cannot return a {what}"));
            }
            returns = Some(ty);
        }
        let signature = self.signature(&name.text, &types);
        // A script can hide functions of the library, so that it keeps working when the library gets new ones. That of a
        // sprite can also hide the ones of the stage.
        // Every file can use what is in the library.
        let home = if self.in_library { Home::default() } else { self.home };
        let is_same = |other: &&Function| {
            !other.is_version
                && other.name == name.text
                && (other.in_library, other.from_stage) == (self.in_library, self.from_stage)
                && other.types.len() == types.len()
                && other.types.iter().zip(&types).all(|(taken, arg)| taken.fits(*arg))
                && other.home.clashes(home)
        };
        if let Some(other) = self.functions.iter().find(is_same) {
            let hint = self.other_file_hint(other.home);
            return fail(name.span, format!("function `{signature}` already exists{hint}"));
        }
        let leaves_lists = returns_list || returns.is_some_and(|ty| self.has_lists(ty));
        self.functions.push(Function {
            name: name.text.clone(),
            home,
            signature,
            params: parts,
            types,
            names: function.params.iter().map(|param| param.name.text.clone()).collect(),
            defaults,
            places,
            instance: String::new(),
            returns,
            returns_list,
            results: returns.filter(|_| !leaves_lists).map_or(0, |ty| self.types(ty).len()),
            body: FunctionBody::Block { statements: Vec::new() },
            in_library: self.in_library,
            from_stage: self.from_stage,
            first_call: None,
            used: false,
            is_version: false,
            span: name.span,
            sprite_only: None,
            // The lists that it leaves belong to one script, so every script needs its own version.
            pauses: leaves_lists,
            no_refresh: function.no_refresh,
            needs_refresh: None,
            calls: BTreeSet::new(),
            cycle: BTreeSet::new(),
            circle: None,
        });
        let places = (bindings..self.bindings.len()).collect();
        self.signatures.push(Signature { params, places });
        if function.stdcall {
            // Every call becomes this block, so what is in it has to be known.
            self.body(function, id)?;
        }
        Ok(id)
    }

    /// What a parameter is if a call leaves it out.
    fn default_argument(
        &mut self,
        param: &ast::Param,
        params: &[ast::Param],
        ty: Ty,
        kind: TakenKind,
    ) -> Result<Option<Operand>> {
        let Some(default) = &param.default else { return Ok(None) };
        if kind != TakenKind::Value {
            let what = if param.is_ref { "`ref` parameter" } else { "list" };
            return fail(default.span, format!("a {what} always needs a value in the call"));
        }
        if let ast::ExprKind::Variable(name) = &default.kind
            && params.iter().any(|param| param.name.text == *name)
        {
            return fail(
                default.span,
                "this cannot use another parameter, because it is the same for every call",
            );
        }
        self.note_new(default, Some((ty, false)))?;
        let later = "this has to be a value that is known before anything runs, such as 0 or a constant";
        let (value, _) =
            self.known_or_fail(default.span, later, |checker| Ok((checker.expect_any(default, ty)?, ty)))?;
        Ok(Some(value))
    }

    /// Checks the statements of a function that is declared already.
    fn define_function(&mut self, function: &ast::Function, id: FunctionId) -> Result<()> {
        if function.stdcall { Ok(()) } else { self.body(function, id) }
    }

    fn body(&mut self, function: &ast::Function, id: FunctionId) -> Result<()> {
        let name = &function.name;
        let outside = self.visible.len();
        let Signature { params, places, .. } = &self.signatures[id.0];
        self.visible.extend(places);
        // Scratch cannot change what a block is given, so these parameters are only where a variable starts from.
        let (changed, params): (Vec<Param>, Vec<Param>) =
            params.iter().cloned().partition(|param| function.changed.contains(&param.name));
        self.current = Some(Current {
            id,
            name: name.text.clone(),
            params,
            returns: self.functions[id.0].returns,
            returns_list: self.functions[id.0].returns_list,
            is_binding: function.stdcall,
            no_refresh: function.no_refresh,
            sprite_only: None,
        });
        self.calls.clear();
        self.pauses = false;
        self.needs_refresh = None;
        let (names, sent) = (self.names.len(), self.sent.len());
        let body = if function.stdcall {
            let hook = self.binding(function)?;
            // Scripts know the function, and not the block behind it.
            self.needs_refresh = self.needs_refresh.take().map(|_| name.text.clone());
            FunctionBody::Binding(hook)
        } else {
            let mut statements = Vec::new();
            for Param { name, ty, start } in changed {
                let value = param_value(ty, start..start + self.types(ty).len());
                statements.push(Stmt::Set(self.declare(&name, ty, false, Scope::Function(id)), value, None));
            }
            statements.append(&mut self.block(&function.body)?);
            if let Some(ty) = self.functions[id.0].returns
                && !always_returns(&statements)
            {
                let ty = self.returned_name(ty, self.functions[id.0].returns_list);
                return fail(
                    name.span,
                    format!("function `{}` can finish without returning a {ty}", name.text),
                );
            }
            FunctionBody::Block { statements }
        };
        // Versions of functions for every type have set theirs already.
        for name in self.names[names..].iter_mut().filter(|name| name.function.is_none()) {
            (name.function, name.from_stage) = (Some(function.name.span), self.from_stage);
        }
        for message in self.sent[sent..].iter_mut().filter(|message| message.function.is_none()) {
            message.function = Some(function.name.span);
        }
        let Current { mut sprite_only, .. } = self.current.take().expect("it was set above");
        if function.stdcall {
            sprite_only = sprite_only.map(|_| name.text.clone());
        }
        self.visible.truncate(outside);
        let checked = &mut self.functions[id.0];
        checked.body = body;
        checked.sprite_only = sprite_only;
        checked.pauses |= self.pauses;
        checked.needs_refresh = self.needs_refresh.take();
        checked.calls = std::mem::take(&mut self.calls);
        Ok(())
    }

    /// The type that a function returns, for messages.
    fn returned_name(&self, ty: Ty, is_list: bool) -> String {
        self.type_name(ty) + if is_list { "[]" } else { "" }
    }

    /// Checks something that can only use the first `count` of the variables that are declared so far.
    fn seeing<T>(&mut self, count: usize, check: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let later = self.visible.split_off(count);
        let result = check(self);
        self.visible.extend(later);
        result
    }

    /// The same for something that can only use constants, such as what a field starts from.
    fn seeing_constants<T>(&mut self, check: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let constants = self.visible.iter().copied().filter(|index| {
            let Binding { constant, scope, .. } = &self.bindings[*index];
            constant.is_some() && matches!(scope, Scope::Stage | Scope::TopLevel)
        });
        let constants = constants.collect();
        let visible = std::mem::replace(&mut self.visible, constants);
        let params = self.current.as_mut().map(|current| std::mem::take(&mut current.params));
        let result = check(self);
        self.visible = visible;
        if let (Some(current), Some(params)) = (&mut self.current, params) {
            current.params = params;
        }
        result
    }

    /// Checks what depends on what functions call, once all of them are known.
    fn finish(&mut self) -> Result<()> {
        for circle in order::circles(&self.functions) {
            if circle.len() == 1 && !self.functions[circle[0]].calls.contains(&circle[0]) {
                continue;
            }
            // Scratch lets other scripts run whenever a custom block runs itself.
            circle.iter().for_each(|id| self.functions[*id].pauses = true);
        }
        self.spread();
        self.check_plain_clones()?;
        for Site { caller, function, span, .. } in &self.sites {
            let called = &self.functions[function.0];
            let name = &called.name;
            let reason = |cause: &String| match name == cause {
                true => format!("`{name}`"),
                false => format!("`{name}` uses `{cause}`, which"),
            };
            let Some(caller) = caller.map(|caller| caller.0) else {
                if let Some(cause) = called.sprite_only.as_ref().filter(|_| self.is_stage) {
                    return fail(*span, only_for_sprites(&reason(cause)));
                }
                continue;
            };
            if let Some(cause) = called.needs_refresh.as_ref().filter(|_| self.functions[caller].no_refresh) {
                return fail(*span, would_freeze(&reason(cause)));
            }
        }
        self.check_places()
    }

    /// What is true for a function because of the ones that it calls.
    fn spread(&mut self) {
        loop {
            let mut has_changed = false;
            for index in 0..self.functions.len() {
                for called in self.functions[index].calls.clone() {
                    let Function { pauses, sprite_only, needs_refresh, .. } = self.functions[called].clone();
                    let function = &mut self.functions[index];
                    // Scripts know a `[stdcall]` function, and not what is in it.
                    let is_binding = matches!(function.body, FunctionBody::Binding(_));
                    let name = function.name.clone();
                    let cause = |cause: String| if is_binding { name.clone() } else { cause };
                    has_changed |= pauses && !function.pauses;
                    function.pauses |= pauses;
                    if let Some(found) = sprite_only.filter(|_| function.sprite_only.is_none()) {
                        function.sprite_only = Some(cause(found));
                        has_changed = true;
                    }
                    if let Some(found) = needs_refresh.filter(|_| function.needs_refresh.is_none()) {
                        function.needs_refresh = Some(cause(found));
                        has_changed = true;
                    }
                }
            }
            if !has_changed {
                break;
            }
        }
    }

    /// Fails if a function changes a constant, or the row of a list of lists that it only got a copy of.
    fn check_places(&self) -> Result<()> {
        let mut changed = BTreeSet::new();
        for function in &self.functions {
            if let FunctionBody::Block { statements } = &function.body {
                changed.extend(lost::written(statements));
            }
        }
        loop {
            let before = changed.len();
            for Site { function, places, .. } in &self.sites {
                for (own, given) in self.functions[function.0].places.iter().zip(places) {
                    if own.parts.iter().any(|part| changed.contains(part)) {
                        changed.extend(&given.parts);
                    }
                }
            }
            if changed.len() == before {
                break;
            }
        }
        for Site { function, places, span, .. } in &self.sites {
            let Function { name, places: own, .. } = &self.functions[function.0];
            for (own, given) in own.iter().zip(places) {
                let is_changed = |(own, given): (&VarId, &VarId)| {
                    changed.contains(own) && self.variables[given.0].is_constant
                };
                if own.parts.iter().zip(&given.parts).any(is_changed) {
                    let part = given.parts[0];
                    if let Some(index) = self.enum_lists.iter().position(|id| *id == part) {
                        let message = format!(
                            "`{name}` changes what it is given, but the values of the enum `{0}` cannot change; copy \
                             them first, as in `{0}[] copy = {0};`",
                            self.enums[index].name
                        );
                        return fail(*span, message);
                    }
                    let constant = self.bindings.iter().find(|binding| binding.parts.contains(&part));
                    let constant = &constant.expect("something declares it").name;
                    let message = format!(
                        "`{name}` changes what it is given, but `{constant}` is a constant; copy it first, as in \
                         `let copy = {constant};`"
                    );
                    return fail(*span, message);
                }
            }
        }
        for (function, place, span) in &self.copied_rows {
            let Function { name, places, .. } = &self.functions[function.0];
            if places[*place].parts.iter().any(|part| changed.contains(part)) {
                let message = format!(
                    "`{name}` changes what it is given, but this is only a copy; put it in a variable first, and store \
                     that here after the call"
                );
                return fail(*span, message);
            }
        }
        Ok(())
    }

    /// A statement outside every function and `on` block, which has to declare a variable.
    fn top_level(&mut self, statement: &ast::Stmt) -> Result<Vec<(VarId, Initial)>> {
        let ast::StmtKind::Declare { name, value, kept, .. } = &statement.kind else {
            let message = "this has to go inside `on started { }` or another `on` block";
            return fail(statement.span, message);
        };
        // These values are part of the project, and are there before anything runs.
        let (_, checked) = self.in_advance(|checker| {
            let mut checked = Vec::new();
            checker.statement(statement, &mut checked)?;
            Ok(checked)
        })?;
        if let Some((kept, span)) = kept {
            let Binding { ty, is_list, parts, .. } = self.bindings.last().expect("it was just declared");
            if *kept == Kept::Cloud {
                self.check_cloud(name, *ty, *is_list, *span)?;
            }
            parts.iter().for_each(|id| self.variables[id.0].kept = Some(*kept));
        }
        let parts = &self.bindings.last().expect("it was just declared").parts;
        let unknown = match self.known_after(&checked, parts) {
            Ok(initial) => return Ok(initial),
            Err(unknown) => unknown,
        };
        // For a list, only one of the items can be the mistake.
        if let (ast::ExprKind::List(written), Some((Stmt::Fill(_, items), before))) =
            (&value.kind, checked.split_last())
        {
            for (item, written) in items.iter().zip(written) {
                let ty = self.bindings.last().expect("it was just declared").ty;
                if let Err(unknown) = self.known_value(before, item, ty) {
                    let later = "the items of a list outside an `on` block have to be known before anything runs, such \
                                 as 0 or a constant; add this one in `on started { }`";
                    return fail(written.span, unknown.message(later));
                }
            }
        }
        let later = "a variable outside an `on` block has to start from a value that is known before anything runs, such \
                     as 0 or a constant; set it to this in `on started { }`";
        fail(value.span, unknown.message(later))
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
        let is_clone = kind == Event::Cloned;
        let params = if is_clone { Vec::new() } else { self.event_params(event)? };
        let mut body = if is_clone { self.clone_params(event)? } else { Vec::new() };
        body.append(&mut self.block(&event.body)?);
        self.visible.truncate(outside);
        self.event = None;
        Ok(EventScript { event: kind, params, body, calls: std::mem::take(&mut self.calls) })
    }

    /// Creates the variables for the values that clones get. All `on cloned` blocks take the same as this one.
    fn declare_clone_values(&mut self, event: &ast::Event, has_others: bool) -> Result<()> {
        for param in &event.params {
            let ty = self.resolve(&param.ty)?;
            if param.is_list || self.has_lists(ty) {
                return fail(param.name.span, NO_LISTS_FOR_CLONES);
            }
            let ids = self.declare(&format!("clone {}", param.name.text), ty, false, Scope::TopLevel);
            self.clone_values.push((ty, ids));
            if has_others {
                let name = format!("own clone {}", param.name.text);
                let kept = self.declare(&name, ty, false, Scope::TopLevel);
                self.kept_clone_values.push(kept);
            }
        }
        Ok(())
    }

    /// Declares what `on cloned` gets, and sets it to what the clone brings.
    fn clone_params(&mut self, event: &ast::Event) -> Result<Vec<Stmt>> {
        let mut statements = Vec::new();
        for (index, ast::Param { name, ty, is_list, is_ref, .. }) in event.params.iter().enumerate() {
            self.check_event_param(name)?;
            if *is_ref {
                return fail(name.span, "a clone gets a copy of its values, so there is no `ref` here");
            }
            let ty = self.resolve(ty)?;
            if *is_list || self.has_lists(ty) {
                return fail(name.span, NO_LISTS_FOR_CLONES);
            }
            let known = self.clone_values.get(index).filter(|(known, _)| *known == ty);
            let Some((_, from)) = known.filter(|_| event.params.len() == self.clone_values.len()) else {
                let message = format!(
                    "every `on cloned` with values has to take the same ones, and the first one takes {}",
                    self.clone_types()
                );
                return fail(name.span, message);
            };
            let value = variables(&from.clone(), ty);
            let ids = self.declare(&name.text, ty, false, self.scope());
            statements.push(Stmt::Set(ids, value, None));
        }
        Ok(statements)
    }

    /// The types that `on cloned` takes, for messages.
    fn clone_types(&self) -> String {
        let types = self.clone_values.iter().map(|(ty, _)| format!("`{}`", self.type_name(*ty)));
        types.collect::<Vec<_>>().join(" and ")
    }

    /// Whether this is the `create_clone` of the library.
    fn is_create_clone(&self, call: &ast::Call) -> bool {
        call.name.text == CREATE_CLONE && !self.is_replaced(CREATE_CLONE)
    }

    /// `create_clone(...)`, which sets the variables for the values first.
    fn create_clone(&mut self, call: &ast::Call, out: &mut Vec<Stmt>) -> Result<Stmt> {
        let span = call.name.span;
        let plain = ast::Call::new(call.name.clone(), Vec::new(), Vec::new());
        let Callee::Function(checked) = self.call(&plain)? else { unreachable!("it is in the library") };
        if self.from_stage {
            self.plain_clones.extend(self.current.as_ref().map(|current| current.id.0));
        } else if self.is_stage {
            if let Some(value) = call.args.first() {
                let message = "a function of the stage cannot give values to a clone, because only the script of the \
                               sprite knows what its `on cloned` takes";
                return fail(value.span, message);
            }
        } else if call.args.len() != self.clone_values.len() {
            let message = if self.clone_values.is_empty() {
                "no `on cloned` takes a value; add `on cloned(num id) { }` with the right type and name for it".into()
            } else {
                let given =
                    if call.args.is_empty() { "no values".into() } else { call.args.len().to_string() };
                format!("`on cloned` takes {}, but this gives it {given}", self.clone_types())
            };
            return fail(span, message);
        }
        let mut stored = Vec::new();
        for (value, (ty, ids)) in call.args.iter().zip(self.clone_values.clone()) {
            stored.push(Stored { ids, value: Source::Value(self.expect_any(value, ty)?) });
        }
        if stored.is_empty() {
            return Ok(Stmt::Call(checked));
        }
        let copy = |from: &[VarId], to: &[VarId], ty| Stored {
            ids: to.to_vec(),
            value: Source::Value(variables(from, ty)),
        };
        let kept = || self.clone_values.iter().zip(&self.kept_clone_values);
        if self.kept_clone_values.is_empty() {
            out.push(Stmt::Store(stored));
            return Ok(Stmt::Call(checked));
        }
        // The new values can call functions that create clones too, so they come first.
        stored.extend(kept().map(|((ty, ids), kept)| copy(ids, kept, *ty)));
        out.push(Stmt::Store(stored));
        out.push(Stmt::Call(checked));
        Ok(Stmt::Store(kept().map(|((ty, ids), kept)| copy(kept, ids, *ty)).collect()))
    }

    /// Fails if a function of the stage creates clones without the values that they need here.
    fn check_plain_clones(&self) -> Result<()> {
        if self.clone_values.is_empty() {
            return Ok(());
        }
        let mut creating = self.plain_clones.clone();
        loop {
            let calls = |function: &Function| function.calls.iter().any(|called| creating.contains(called));
            let functions = self.functions.iter().enumerate();
            let found = functions.filter(|(_, function)| function.from_stage && calls(function));
            let mut more: BTreeSet<usize> = found.map(|(index, _)| index).collect();
            more.extend(&creating);
            if more.len() == creating.len() {
                break;
            }
            creating = more;
        }
        for Site { caller, function, span, .. } in &self.sites {
            let is_own = caller.is_none_or(|caller| self.functions[caller.0].is_own());
            if is_own && creating.contains(&function.0) {
                let message = format!(
                    "`{}` creates a clone without values, but `on cloned` takes {}",
                    self.functions[function.0].name,
                    self.clone_types()
                );
                return fail(*span, message);
            }
        }
        Ok(())
    }

    /// Fails if a value that an `on` block gets cannot have this name.
    fn check_event_param(&self, name: &ast::Name) -> Result<()> {
        check_reserved(name, &["__", "id_"])?;
        if let Some(other) = self.find_variable(&name.text) {
            let shared = if other.scope == Scope::Stage { SHARED_BY_STAGE } else { "" };
            return fail(name.span, format!("variable `{}` already exists{shared}", name.text));
        }
        Ok(())
    }

    /// Declares the values that come with a message, which are variables of the `on` block.
    fn event_params(&mut self, event: &ast::Event) -> Result<Vec<VarId>> {
        let mut ids = Vec::new();
        for ast::Param { name, ty, is_list, is_ref, .. } in &event.params {
            self.check_event_param(name)?;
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
        let mut parts: Vec<(String, Type)> =
            self.parts("", ty, false).into_iter().map(|part| (part.path, part.ty)).collect();
        // Two enums with the same name can have different values.
        self.add_enums(ty, &mut parts);
        MessageValue { ty: self.type_name(ty), parts }
    }

    fn add_enums(&self, ty: Ty, parts: &mut Vec<(String, Type)>) {
        match ty {
            Ty::One(_) => {}
            Ty::Enum(index) => parts.push((self.enums[index].values.join(", "), Type::Str)),
            Ty::Struct(index) => {
                self.structs[index].fields.iter().for_each(|field| self.add_enums(field.ty, parts));
            }
        }
    }

    fn event_kind(&mut self, event: &ast::Event) -> Result<Event> {
        let ast::Name { text: name, span } = &event.name;
        if let Some(param) = event.params.first()
            && EVENTS.contains(&name.as_str())
            && !["received", "cloned"].contains(&name.as_str())
        {
            let message = format!(
                "`on {name}` does not get any values; only `on received(...)` and `on cloned(...)` can"
            );
            return fail(param.name.span, message);
        }
        for arg in &event.args {
            self.note_new(arg, None)?;
        }
        if name == HOOK_HAT {
            return self.hook_hat(event);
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
            "timer_above" | "video_motion_above" => "10",
            "loudness_above" => "50",
            "makey_key_pressed" => "\"space\"",
            "makey_code_pressed" => "\"left up right\"",
            _ => {
                let message = format!(
                    "there is no event `{name}`; the events are `started`, `clicked`, `cloned`, \
                     `key_pressed(...)`, `received(...)`, `backdrop(...)`, `timer_above(...)`, \
                     `loudness_above(...)`, `video_motion_above(...)`, `makey_key_pressed(...)` and \
                     `makey_code_pressed(...)`"
                );
                return fail(*span, message);
            }
        };
        let [arg] = &event.args[..] else {
            return fail(*span, format!("`on {name}` needs one value, as in `on {name}({example})`"));
        };
        if matches!(name.as_str(), "timer_above" | "loudness_above" | "video_motion_above") {
            let message = format!("this has to be a number, as in `on {name}({example})`");
            let (value, _) = self.known_or_fail(arg.span, &message, |checker| checker.value(arg))?;
            let Operand::One(Expr::Number(number)) = value else { return fail(arg.span, message) };
            return Ok(match name.as_str() {
                "timer_above" => Event::TimerAbove(number),
                "video_motion_above" => Event::Hat(Hat {
                    opcode: "videoSensing_whenMotionGreaterThan".into(),
                    inputs: vec![("REFERENCE".into(), HatInput::Number(number))],
                    label: "video motion".into(),
                }),
                _ => Event::LoudnessAbove(number),
            });
        }
        let message =
            format!("this has to be a text that is known before anything runs, as in `on {name}({example})`");
        let known = self.known_or_fail(arg.span, &message, |checker| checker.value(arg))?;
        let (Operand::One(Expr::Text(text)), Ty::One(Type::Str)) = known else {
            return fail(arg.span, message);
        };
        Ok(match name.as_str() {
            "key_pressed" => {
                check_slot(&Expr::Text(text.clone()), &self.keys(), arg.span)?;
                Event::KeyPressed(text.clone())
            }
            "makey_key_pressed" => {
                let keys = MAKEY_KEYS.iter().map(|(key, _)| (*key).to_owned()).collect();
                check_slot(&Expr::Text(text.clone()), &SlotKind::Field(keys), arg.span)?;
                let key = MAKEY_KEYS.iter().find(|(key, _)| *key == text).expect("it was just checked");
                let menu = HatInput::Menu("makeymakey_menu_KEY".into(), key.1.into());
                Event::Hat(Hat {
                    opcode: "makeymakey_whenMakeyKeyPressed".into(),
                    inputs: vec![("KEY".into(), menu)],
                    label: format!("{text} makey key"),
                })
            }
            "makey_code_pressed" => {
                let menu = HatInput::Menu("makeymakey_menu_SEQUENCE".into(), makey_code(&text, arg.span)?);
                Event::Hat(Hat {
                    opcode: "makeymakey_whenCodePressed".into(),
                    inputs: vec![("SEQUENCE".into(), menu)],
                    label: format!("{text} makey code"),
                })
            }
            "received" => {
                check_slot(&Expr::Text(text.clone()), &SlotKind::Message, arg.span)?;
                let name = vec![Some(text.clone())];
                self.received.push(MessageUse {
                    name,
                    values: Vec::new(),
                    span: arg.span,
                    function: None,
                    from_stage: false,
                });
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
                    is_cloned: false,
                });
                Event::Backdrop(text.clone())
            }
        })
    }

    /// Any event of an extension, which is written like a call to `HOOK_VOID`.
    fn hook_hat(&mut self, event: &ast::Event) -> Result<Event> {
        let call = ast::Call::new(event.name.clone(), event.args.clone(), Vec::new());
        let (before, Hook { opcode, slots }) = self.in_advance(|checker| checker.hook(&call))?;
        let mut label = opcode.split_once('_').map_or(opcode.as_str(), |(_, name)| name).to_owned();
        let mut inputs = Vec::new();
        for Slot { key, kind, value, .. } in slots {
            let value = Operand::One(value);
            let value = self.known_value(&before, &value, Ty::One(Type::Str)).unwrap_or(value).one();
            let input = match (value, kind) {
                (Expr::Number(number), SlotKind::Input(_)) => HatInput::Number(number),
                (Expr::Text(text), SlotKind::Input(_)) => HatInput::Text(text),
                (value @ (Expr::Number(_) | Expr::Text(_)), kind) => {
                    let choice = match value {
                        Expr::Text(text) => text,
                        Expr::Number(number) => number_text(number),
                        _ => unreachable!("it is one of these"),
                    };
                    label += &format!(" {choice}");
                    match kind {
                        SlotKind::Menu(menu, _) => HatInput::Menu(menu, choice),
                        _ => HatInput::Field(choice),
                    }
                }
                _ => {
                    let message =
                        format!("\"{key}\" needs a number or text that is known before anything runs");
                    return fail(event.name.span, message);
                }
            };
            inputs.push((key, input));
        }
        Ok(Event::Hat(Hat { opcode, inputs, label }))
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
        waiting.extend(self.structs_of_generics().map(Ty::Struct));
        let mut used = BTreeSet::new();
        while let Some(ty) = waiting.pop() {
            if let Ty::Struct(index) = ty
                && used.insert(index)
            {
                waiting.extend(self.structs[index].fields.iter().map(|field| field.ty));
                waiting.extend(self.table_item(ty));
                if let Some(version) = &self.structs[index].version {
                    used.insert(version.template);
                }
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
            return fail(span, only_for_sprites(&subject));
        }
        Ok(())
    }

    /// Notes that the current code uses something that freezes the project without screen refresh. `cause` is what
    /// makes it do that, which is `name` itself or something inside it.
    fn need_refresh(&mut self, name: &str, cause: &str, span: Span) -> Result<()> {
        if self.current.as_ref().is_some_and(|function| function.no_refresh) {
            let subject =
                if name == cause { format!("`{name}`") } else { format!("`{name}` uses `{cause}`, which") };
            return fail(span, would_freeze(&subject));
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
        let mut checked = Vec::new();
        for statement in statements {
            if self.has_places && !self.in_library {
                checked.push(Stmt::At(statement.span));
            }
            self.statement(statement, &mut checked)?;
        }
        self.visible.truncate(outside);
        Ok(checked)
    }

    /// Adds what a statement turns into, which can be several of them.
    fn statement(&mut self, statement: &ast::Stmt, out: &mut Vec<Stmt>) -> Result<()> {
        let before = std::mem::take(&mut self.before);
        let temporaries = std::mem::take(&mut self.temporaries);
        let mut checked = Vec::new();
        self.copied_items.clear();
        self.labeled_statement(statement, &mut checked).map_err(|error| self.as_written(error))?;
        out.append(&mut self.before);
        out.append(&mut checked);
        (self.before, self.temporaries) = (before, temporaries);
        Ok(())
    }

    /// The same for one that has to stay a single statement.
    fn single_statement(&mut self, statement: &ast::Stmt) -> Result<Stmt> {
        let mut checked = Vec::new();
        self.statement(statement, &mut checked)?;
        Ok(match <[Stmt; 1]>::try_from(checked) {
            Ok([statement]) => statement,
            Err(statements) => Stmt::If(Expr::Bool(true), statements, Vec::new()),
        })
    }

    /// Fails if no variable with this name can be declared here. Returns where it belongs.
    fn new_name(&self, name: &ast::Name) -> Result<Scope> {
        check_reserved(name, &["__", "id_"])?;
        if self.find_param(&name.text).is_some() {
            return fail(name.span, format!("variable `{}` already exists", name.text));
        }
        let scope = self.scope();
        if scope == Scope::TopLevel {
            return self.check_top_level_name(name).map(|()| scope);
        }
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
        Ok(scope)
    }

    fn own_statement(&mut self, statement: &ast::Stmt, out: &mut Vec<Stmt>) -> Result<()> {
        use ast::StmtKind;
        self.note_statement(statement)?;
        let statement = &*self.moved_statement(statement);
        if let StmtKind::Call(call) = &statement.kind
            && self.find_struct(&call.name.text).is_none()
        {
            self.check_labels(call)?;
        }
        let checked = match &statement.kind {
            // Handled together with its loop.
            StmtKind::Labeled { body, .. } => return self.own_statement(body, out),
            StmtKind::Declare { name, ty, is_list, value, kept } => {
                if let Some((kept, span)) = kept
                    && self.scope() != Scope::TopLevel
                {
                    let message = format!(
                        "`{kept}` only works outside every `{{ }}`; a variable in here is new each time this runs"
                    );
                    return fail(*span, message);
                }
                let scope = self.new_name(name)?;
                let ty = ty.as_ref().map(|ty| self.written_type(ty, *is_list, name.span)).transpose()?;
                if let (ast::ExprKind::Nothing, Some((ty, is_list))) = (&value.kind, ty) {
                    if is_list || self.has_lists(ty) {
                        let mut stored = Vec::new();
                        self.store_nothing(ty, is_list, name.span, 0, &mut stored)?;
                        out.extend(self.declare_whole(name, ty, is_list, scope, stored));
                    } else {
                        let value = self.nothing(ty)?;
                        out.push(Stmt::Set(self.declare(&name.text, ty, false, scope), value, None));
                    }
                    return Ok(());
                }
                let (ty, is_list) = (ty.map(|(ty, _)| ty), ty.is_some_and(|(_, is_list)| is_list));
                // Checked before the name exists, so that a variable cannot be used in its own declaration.
                if let Some((stored, ty, is_list)) = self.whole(name, ty, is_list, value)? {
                    out.extend(self.declare_whole(name, ty, is_list, scope, stored));
                    return Ok(());
                }
                let (value, ty) = match ty {
                    Some(ty) => (self.declared_value(name, ty, value)?, ty),
                    None => self.value(value)?,
                };
                Stmt::Set(self.declare(&name.text, ty, false, scope), value, None)
            }
            StmtKind::Constant { name, ty, is_list, value } => {
                let scope = self.new_name(name)?;
                let ty = ty.as_ref().map(|ty| self.written_type(ty, *is_list, name.span)).transpose()?;
                let (ty, is_list) = (ty.map(|(ty, _)| ty), ty.is_some_and(|(_, is_list)| is_list));
                let holds_lists = ty.is_some_and(|ty| self.has_lists(ty))
                    || self.looks_like_list(value)
                    || self.shape(value).is_some_and(|(ty, _)| self.has_lists(ty));
                if is_list || holds_lists {
                    let (before, whole) =
                        self.in_advance(|checker| checker.whole(name, ty, is_list, value))?;
                    let Some((stored, ty, is_list)) = whole else { unreachable!("it has a list in it") };
                    return self.declare_constant_lists(name, ty, is_list, (&before, stored), value.span);
                }
                let later = "a constant needs a value that is known before anything runs, such as 5 or \
                             `2 * SPEED`; use `let` for a variable";
                let (checked, ty) = self.known_or_fail(value.span, later, |checker| match ty {
                    Some(ty) => Ok((checker.declared_value(name, ty, value)?, ty)),
                    None => checker.value(value),
                })?;
                self.declare_constant(&name.text, ty, checked, scope);
                return Ok(());
            }
            StmtKind::Assign { place: place @ ast::Place { index: Some(index), .. }, op, value } => {
                if let Some(mut statements) = self.set_item(place, *op, value)? {
                    out.append(&mut statements);
                    return Ok(());
                }
                self.assign_item(place, index, *op, value)?
            }
            StmtKind::Assign { place: ast::Place { path, index: None, .. }, op, value } => {
                let ast::Path { name, fields } = path;
                self.check_can_change(name)?;
                self.check_item_first(&path.expr())?;
                if self.sprite_named(&name.text).is_some() {
                    let message = format!(
                        "only the script of `{}` can change its variables; send it a message instead, as in \
                         `send(\"hit\", 5);`",
                        name.text
                    );
                    return fail(path.span(), message);
                }
                if let Some(ListAt { lists, ty, used }) = self.list_at(path) {
                    if used == fields.len() && op.is_none() {
                        let mut stored = Vec::new();
                        self.store_list(value, ty, 0, &mut stored)?;
                        out.push(store_in(&lists, stored));
                        return Ok(());
                    }
                    let message = format!(
                        "`{0}` is a list; change one item with `{0}[0]{1} = ...`, or use `add({0}, ...)`",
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
                        out.push(store_in(&variables, stored));
                        return Ok(());
                    }
                    let value = self.expect_any(value, ty)?;
                    out.push(Stmt::Set(variables, value, changed));
                    return Ok(());
                };
                let (variable, shown) = (variables[0], path.text(fields.len()));
                if (op, ty) == (&BinaryOp::Add, Ty::One(Type::Str)) {
                    let added = self.added_text(value, &shown)?;
                    let current = Box::new(Expr::Variable(variable));
                    let joined = Expr::Join(current, Box::new(added));
                    out.push(Stmt::Set(variables, Operand::One(joined), changed));
                    return Ok(());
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
            StmtKind::Call(call) if self.is_list_call(call) => {
                if let Some(mut statements) = self.table_command(call)? {
                    out.append(&mut statements);
                    return Ok(());
                }
                self.list_command(call)?
            }
            StmtKind::Call(call) if self.is_wait(call) => {
                let [condition] = &call.args[..] else {
                    let message = format!("`{WAIT_UNTIL}` needs exactly one condition");
                    return fail(call.name.span, message);
                };
                self.pauses = true;
                self.need_refresh(WAIT_UNTIL, WAIT_UNTIL, call.name.span)?;
                Stmt::WaitUntil(self.expect(condition, Type::Bool)?)
            }
            StmtKind::Call(call) if self.is_create_clone(call) => self.create_clone(call, out)?,
            StmtKind::Call(call) if self.is_show(call) => self.show(call)?,
            StmtKind::Call(call) if self.is_built_in(call, PRINT) => self.print(call)?,
            StmtKind::Call(call) if self.is_built_in(call, ASSERT) => self.assert(call, statement.span)?,
            StmtKind::Call(call) if self.is_send(call) => self.send(call)?,
            StmtKind::Call(call)
                if self.find_struct(&call.name.text).is_some()
                    || self.enum_called(call).is_some()
                    || self.built_in(call)?.is_some() =>
            {
                return fail(call.name.span, format!("the value of `{}` is not used", call.name.text));
            }
            StmtKind::Call(call) => match self.whole_call(call)? {
                Callee::Function(checked) => {
                    let function = &self.functions[checked.function.0];
                    let only_gives_value =
                        matches!(function.body, FunctionBody::Binding(_)) || function.is_text_search();
                    if function.returns.is_some() && only_gives_value {
                        return fail(
                            call.name.span,
                            format!("the value of `{}` is not used", call.name.text),
                        );
                    }
                    if !self.from_stage {
                        self.statement_calls.insert(call.name.span.start);
                    }
                    out.push(Stmt::Call(checked));
                    for item in std::mem::take(&mut self.changed_items) {
                        let mut statements = self.write_back(item, call.name.span);
                        out.append(&mut statements);
                    }
                    return Ok(());
                }
                Callee::Hook(_) if call.name.text != HOOK_VOID => {
                    return fail(call.name.span, format!("the value of `{}` is not used", call.name.text));
                }
                Callee::Hook(hook) => Stmt::Hook(hook),
            },
            StmtKind::Break(label) => self.jump(label.as_ref(), true, out),
            StmtKind::Continue(label) => self.jump(label.as_ref(), false, out),
            StmtKind::Return(value) => {
                Stmt::Return(self.return_value(value.as_ref(), statement.span, out)?)
            }
            StmtKind::If { condition, body, otherwise } => {
                let condition = &*self.moved(condition);
                Stmt::If(self.expect(condition, Type::Bool)?, self.block(body)?, self.block(otherwise)?)
            }
            StmtKind::While { condition, body } => {
                let condition = &*self.moved(condition);
                self.pauses = true;
                Stmt::While(self.expect(condition, Type::Bool)?, self.block(body)?)
            }
            StmtKind::DoWhile { body, condition } => {
                self.pauses = true;
                let outside = self.visible.len();
                let again = self.declare("do again", Ty::One(Type::Bool), false, self.scope());
                let body = self.block(body)?;
                let set = |value| Box::new(Stmt::Set(again.clone(), Operand::One(value), None));
                let condition = self.apart_value(|checker| {
                    checker.expect(&checker.moved(condition), Type::Bool).map(Operand::One)
                })?;
                let checked = Stmt::For {
                    start: set(Expr::Bool(true)),
                    condition: Expr::Variable(again[0]),
                    step: set(condition.one()),
                    body,
                    is_own: true,
                };
                self.visible.truncate(outside);
                checked
            }
            StmtKind::For { start, condition, step, body } => {
                self.pauses = true;
                // The variable is there for the whole loop, but not after it.
                let outside = self.visible.len();
                self.statement(start, out)?;
                let start =
                    Box::new(out.pop().unwrap_or(Stmt::If(Expr::Bool(false), Vec::new(), Vec::new())));
                self.note_new(condition, None)?;
                let condition = &*self.moved(condition);
                let checked = Stmt::For {
                    start,
                    is_own: self.visible.len() > outside,
                    condition: self.expect(condition, Type::Bool)?,
                    step: Box::new(self.single_statement(step)?),
                    body: self.block(body)?,
                };
                self.visible.truncate(outside);
                checked
            }
            StmtKind::ForEach(each) => {
                self.pauses = true;
                let outside = self.visible.len();
                self.for_each(each, out)?;
                self.visible.truncate(outside);
                return Ok(());
            }
            StmtKind::Repeat { count, body, has_break } => {
                self.pauses = true;
                let outside = self.visible.len();
                let rounds = self.expect(&self.moved(count), Type::Num)?;
                let rounds = known(&rounds).unwrap_or(rounds);
                let checked = if *has_break {
                    self.counted_down(rounds, body)?
                } else {
                    Stmt::Repeat(rounds, self.block(body)?)
                };
                self.visible.truncate(outside);
                checked
            }
            StmtKind::Switch { value, cases, otherwise } => {
                let outside = self.visible.len();
                self.switch(value, cases, otherwise.as_deref(), out)?;
                self.visible.truncate(outside);
                return Ok(());
            }
        };
        out.push(checked);
        Ok(())
    }

    /// `repeat (count) { }` with a `break` in it, which Scratch's own block for this has no room for.
    fn counted_down(&mut self, rounds: Expr, body: &[ast::Stmt]) -> Result<Stmt> {
        let left = self.declare("rounds left", Ty::One(Type::Num), false, self.scope())[0];
        // Scratch rounds the number, and halves go up.
        let last = Box::new(Expr::Number(0.5));
        Ok(Stmt::For {
            start: Box::new(Stmt::Set(vec![left], Operand::One(rounds), None)),
            condition: Expr::Binary(BinaryOp::GreaterEqual, Box::new(Expr::Variable(left)), last),
            step: Box::new(Stmt::Change(left, Expr::Number(-1.0), None)),
            body: self.block(body)?,
            is_own: true,
        })
    }

    /// Creates the list with all values of an enum. The project only has it if something uses it.
    fn create_enum_list(&mut self, index: usize) {
        let Enum { name, values, .. } = &self.enums[index];
        let (name, values) = (format!("{name} values"), values.iter().cloned().map(Expr::Text).collect());
        let id = self.scratch_variable(&name, Type::Str, true, Scope::TopLevel);
        self.variables[id.0].is_constant = true;
        self.variables[id.0].is_enum = true;
        let values = Initial::List(values);
        self.constants.insert(id, values.clone());
        self.initial.push((id, values));
        self.enum_lists.push(id);
    }

    /// If this is the list with all values of an enum, these values.
    fn enum_values(&self, list: VarId) -> Option<&[String]> {
        let index = self.enum_lists.iter().position(|id| *id == list)?;
        Some(&self.enums[index].values)
    }

    /// The position of a value in its enum, to compare it with others.
    fn enum_position(&self, index: usize, value: Expr) -> Expr {
        let list = self.enum_lists[index];
        let place = match &value {
            Expr::Text(name) => self.enums[index].values.iter().position(|value| value == name),
            _ => None,
        };
        match place {
            Some(place) => Expr::Number(place as f64),
            None => Expr::IndexOf(vec![list], Box::new(Operand::One(value)), Search::Scratch),
        }
    }

    /// `Name(text, other)`, which is the value of an enum with this name, or `other` if there is none. Like Scratch, this
    /// ignores upper and lower case.
    fn enum_value(&mut self, call: &ast::Call, index: usize) -> Result<Operand> {
        let Enum { name, values, .. } = &self.enums[index];
        let (name, values) = (name.clone(), values.clone());
        let (text, other) = match &call.args[..] {
            [text] => (text, None),
            [text, other] => (text, Some(other)),
            _ => {
                let message =
                    format!("`{name}` needs a text here, as in `{name}(text, {name}.{})`", values[0]);
                return fail(call.name.span, message);
            }
        };
        let value = self.value(text)?;
        if value.1 == Ty::Enum(index) {
            return fail(text.span, format!("this is a {name} already"));
        }
        let value = self.expected(text, value, Type::Str)?;
        let other = match other {
            Some(other) => Some(self.apart_value(|checker| checker.expect_any(other, Ty::Enum(index)))?),
            None => None,
        };
        if let Some(Expr::Text(known)) = known(&value) {
            let found = values.iter().find(|value| value.to_lowercase() == known.to_lowercase());
            return match (found, other) {
                (Some(found), _) => Ok(Operand::One(Expr::Text(found.clone()))),
                (None, Some(other)) => Ok(other),
                (None, None) => {
                    let values: Vec<String> = values.iter().map(|value| format!("`{value}`")).collect();
                    let message =
                        format!("`{name}` has no value with this name; it has {}", values.join(" and "));
                    fail(text.span, message)
                }
            };
        }
        let Some(other) = other else {
            let message = format!(
                "this text may not be the name of any value, so `{name}` also needs what to use then, as in \
                 `{name}({}, {name}.{})`",
                if text.path().is_some() { text_of(text) } else { "text".into() },
                values[0]
            );
            return fail(call.name.span, message);
        };
        let list = self.enum_lists[index];
        // It is needed twice.
        let (before, value) = if matches!(value, Expr::Variable(_) | Expr::Param(_)) {
            (Vec::new(), value)
        } else {
            let ids = self.temporary(Ty::One(Type::Str), false);
            let stored = store_in(&ids, vec![(0..1, Source::Value(Operand::One(value)))]);
            (vec![stored], Expr::Variable(ids[0]))
        };
        let search = || Box::new(Operand::One(value.clone()));
        let is_there = Expr::Contains(vec![list], search(), Search::Scratch);
        let place = Expr::IndexOf(vec![list], search(), Search::Scratch);
        let found = Expr::Item(list, Box::new(place));
        let chosen = Expr::Choose(Box::new(is_there), Box::new(found), Box::new(other.one()));
        Ok(after(before, Operand::One(chosen)))
    }

    /// Whether this turns a text into a value of an enum, and of which one.
    fn enum_called(&self, call: &ast::Call) -> Option<usize> {
        let name = &call.name.text;
        self.enum_type(name).filter(|index| match self.enums[*index].home.is_private {
            // It hides functions of other files.
            true => !self.has_private(name, Kind::Function),
            false => !self.declares(name, Kind::Function) && !self.is_replaced(name),
        })
    }

    /// `list[index] = value` or `list[index][column] = value`, or with an operator.
    fn assign_item(
        &mut self,
        place: &ast::Place,
        index: &ast::Expr,
        op: Option<BinaryOp>,
        value: &ast::Expr,
    ) -> Result<Stmt> {
        self.check_between(place)?;
        let ast::Place { path: list, column, fields, .. } = place;
        self.check_can_change(&list.name)?;
        let name = list.text(list.fields.len());
        let (lists, ty, index) = match (self.grid_at(list), column) {
            (Some((_, used)), _) if used < list.fields.len() => {
                return fail(list.span(), item_first(&list.text(used), &list.fields[used..]));
            }
            (Some((grid, _)), None) => {
                if let Some(field) = fields.first() {
                    return fail(field.span, item_first(&format!("{name}[...]"), fields));
                }
                if op.is_some() {
                    let message = format!(
                        "`{name}[...]` is a list; change one item with `{name}[0][0] = ...`, or use \
                         `add({name}[0], ...)`"
                    );
                    return fail(list.span(), message);
                }
                let index = self.item_index(grid.ends, &name, index)?;
                let row = self.held_list(value, grid.item)?;
                let args = vec![RowArg::Value(Operand::One(index)), RowArg::List(row.ids)];
                return Ok(self.row_call("replace_row", &grid, args, list.span()));
            }
            (Some((grid, _)), Some(column)) => {
                let index = self.cell(&grid, &name, index, column)?;
                (grid.items, grid.item, index)
            }
            (None, column) => {
                let (lists, ty) = self.list_variable(list)?;
                if let Some(column) = column {
                    return fail(list.span().to(column.span), self.no_list(&format!("{name}[...]"), ty));
                }
                let index = self.item_index(lists[0], &name, index)?;
                (lists, ty, index)
            }
        };
        let (range, ty) = self.fields(ty, fields)?;
        let lists = lists[range].to_vec();
        let Some(op) = op else {
            return Ok(Stmt::Replace(lists, index, self.expect_any(value, ty)?));
        };
        let column = if column.is_some() { "[...]" } else { "" };
        let item = format!("{name}[...]{column}{}", ast::fields_text(fields));
        let adds_text = (op, ty) == (BinaryOp::Add, Ty::One(Type::Str));
        if !adds_text {
            self.check_changes_number(ty, list.span(), &item)?;
        }
        let value = if adds_text { self.added_text(value, &item)? } else { self.expect(value, Type::Num)? };
        Ok(Stmt::Update(lists[0], index, op, value))
    }

    /// The index of an item among the ones of all rows. `name` is the list of lists.
    fn cell(&mut self, grid: &Grid, name: &str, row: &ast::Expr, column: &ast::Expr) -> Result<Expr> {
        let row = self.item_index(grid.ends, name, row)?;
        let column = self.list_index(&format!("{name}[...]"), column)?;
        Ok(Expr::Cell(grid.ends, Box::new(row), Box::new(column)))
    }

    /// Fails if a variable or item that is changed with `-=` or the like does not hold a number.
    fn check_changes_number(&self, ty: Ty, span: Span, name: &str) -> Result<()> {
        if ty == Ty::One(Type::Num) {
            return Ok(());
        }
        let ty = self.type_name(ty);
        fail(span, format!("only a num can be changed like this, but `{name}` is a {ty}"))
    }

    /// What a `return` returns. Lists go into `out` instead, which leaves them where the call finds them.
    fn return_value(
        &mut self,
        value: Option<&ast::Expr>,
        statement: Span,
        out: &mut Vec<Stmt>,
    ) -> Result<Option<Operand>> {
        let Some(Current { name, returns, returns_list, .. }) = &self.current else {
            return match value {
                Some(value) => fail(value.span, "cannot return a value outside a function"),
                None => Ok(None),
            };
        };
        let returns_list = *returns_list;
        match (value, *returns) {
            (None, None) => Ok(None),
            (None, Some(ty)) => {
                let ty = self.returned_name(ty, returns_list);
                fail(statement, format!("`{name}` must return a {ty}"))
            }
            (Some(value), None) => fail(value.span, format!("`{name}` does not return a value")),
            (Some(value), Some(ty)) if returns_list || self.has_lists(ty) => {
                let mut stored = Vec::new();
                if returns_list {
                    self.store_list(value, ty, 0, &mut stored)?;
                } else {
                    self.store(value, ty, 0, &mut stored)?;
                }
                let ids = self.returned(ty, returns_list);
                // Whatever another function has just returned is there already.
                let is_there = stored.iter().all(|(range, source)| match source {
                    Source::List(lists) => ids[range.clone()] == lists[..],
                    Source::Value(Operand::One(Expr::Variable(id))) => ids[range.start] == *id,
                    Source::Value(Operand::Struct(StructValue::Variables(from))) => {
                        ids[range.clone()] == from[..]
                    }
                    _ => false,
                });
                if !is_there {
                    out.push(store_in(&ids, stored));
                }
                Ok(None)
            }
            (Some(value), Some(ty)) => self.expect_any(value, ty).map(Some),
        }
    }

    /// Where functions leave a list, or a struct with lists in it, that they return.
    fn returned(&mut self, ty: Ty, is_list: bool) -> Vec<VarId> {
        let name = format!("returned {}", self.returned_name(ty, is_list));
        let parts = self.parts(&name, ty, is_list);
        let ids = parts
            .into_iter()
            .map(|part| self.scratch_variable(&part.path, part.ty, part.is_list, Scope::Returned));
        ids.collect()
    }

    /// Variables or lists that only exist for the current statement.
    fn temporary(&mut self, ty: Ty, is_list: bool) -> Vec<VarId> {
        self.temporaries += 1;
        let parts = self.parts(&format!("list {}", self.temporaries), ty, is_list);
        let scope = if self.is_in_advance { Scope::Advance } else { self.scope() };
        let ids =
            parts.into_iter().map(|part| self.scratch_variable(&part.path, part.ty, part.is_list, scope));
        ids.collect()
    }

    /// The variables or lists with the list, or the struct with lists in it, that this gives. If it is not a variable,
    /// `before` gets what fills them. The next call can change what is in the ones for returned values. `expected` is
    /// the type for an empty list.
    fn held(&mut self, expr: &ast::Expr, expected: Option<(Ty, bool)>) -> Result<Held> {
        if let Some(path) = expr.path()
            && let Some(ListAt { lists, ty, used }) = self.list_at(&path)
            && used == path.fields.len()
        {
            return Ok(Held { ids: lists, ty, is_list: true });
        }
        match &expr.kind {
            ast::ExprKind::List(_) => {
                let name = ast::Name { text: String::new(), span: expr.span };
                let (ty, is_list) = expected.map_or((None, false), |(ty, is_list)| (Some(ty), is_list));
                let whole = self.whole(&name, ty, is_list, expr)?;
                let (stored, ty, is_list) = whole.expect("it is a list");
                let ids = self.temporary(ty, is_list);
                self.before.push(store_in(&ids, stored));
                return Ok(Held { ids, ty, is_list });
            }
            ast::ExprKind::Item { list, index } if self.looks_like_grid(list) => {
                let grid = self.grid(list, &[index])?;
                let index = self.item_index(grid.ends, &text_of(list), index)?;
                let ids = self.temporary(grid.item, true);
                let args = vec![RowArg::Value(Operand::One(index)), RowArg::List(ids.clone())];
                let copy = self.row_call("copy_row", &grid, args, expr.span);
                self.before.push(copy);
                return Ok(Held { ids, ty: grid.item, is_list: true });
            }
            ast::ExprKind::Field { object, field }
                if self.shape(expr).is_some_and(|(_, is_list)| is_list) =>
            {
                let (value, ty) = self.value(object)?;
                let (range, field) = self.field(ty, field)?;
                let (ty, is_list) = (field.ty, field.is_list);
                let Operand::Struct(value) = value else { unreachable!("only structs have fields") };
                let ids = self.unwrap(value).expect("structs with lists are always in variables");
                return Ok(Held { ids: ids[range].to_vec(), ty, is_list });
            }
            ast::ExprKind::Call(call) if self.is_own_call(call) => {
                if let Callee::Function(checked) = self.call(call)? {
                    let Function { returns, returns_list, .. } = self.functions[checked.function.0];
                    if let Some(ty) = returns.filter(|ty| returns_list || self.has_lists(*ty)) {
                        let ids = self.returned(ty, returns_list);
                        self.before.push(Stmt::Call(checked));
                        return Ok(Held { ids, ty, is_list: returns_list });
                    }
                    let found = returns.map_or("nothing".into(), |ty| self.type_name(ty));
                    return fail(expr.span, format!("expected a list, found {found}"));
                }
            }
            _ => {}
        }
        if let Some(held) = self.held_item(expr)? {
            return Ok(held);
        }
        let (value, ty) = self.value(expr)?;
        if let Operand::Struct(value) = value
            && self.has_lists(ty)
            && let Some(ids) = self.unwrap(value)
        {
            return Ok(Held { ids, ty, is_list: false });
        }
        let found = self.type_name(ty);
        fail(expr.span, format!("expected a list, such as `[]`, or the name of one, found {found}"))
    }

    /// The same for a list whose items have this type.
    fn held_list(&mut self, expr: &ast::Expr, ty: Ty) -> Result<Held> {
        let held = self.held(expr, Some((ty, true)))?;
        if held.is_list && held.ty == ty {
            return Ok(held);
        }
        let (expected, found) = (self.type_name(ty), self.returned_name(held.ty, held.is_list));
        fail(expr.span, format!("expected {expected}[], found {found}"))
    }

    /// The variables that a struct is in, with what has to run first in `before`.
    fn unwrap(&mut self, value: StructValue) -> Option<Vec<VarId>> {
        match value {
            StructValue::Variables(ids) => Some(ids),
            StructValue::After(mut statements, value) => {
                self.before.append(&mut statements);
                self.unwrap(*value)
            }
            _ => None,
        }
    }

    /// Makes sure that calls after this do not change it.
    fn keep(&mut self, held: Held) -> Held {
        if self.variables[held.ids[0].0].scope != Scope::Returned {
            return held;
        }
        let ids = self.temporary(held.ty, held.is_list);
        let mut stored = Vec::new();
        self.copy_held(&held, 0, &mut stored);
        self.before.push(store_in(&ids, stored));
        Held { ids, ..held }
    }

    /// The list of lists that this gives. `others` are used together with it.
    fn grid(&mut self, expr: &ast::Expr, others: &[&ast::Expr]) -> Result<Grid> {
        let held = self.held(expr, None)?;
        let held = if others.iter().any(|other| has_call(other)) { self.keep(held) } else { held };
        let item = self.grid_item(held.ty).expect("it looks like a list of lists");
        Ok(split_grid(item, &held.ids))
    }

    /// Adds what the parts of something become if it is a copy of this.
    fn copy_held(&mut self, held: &Held, start: usize, out: &mut Parts) {
        if let Some(values) = self.enum_values(held.ids[0]) {
            // These are known before anything runs.
            let values = values.iter().map(|value| Operand::One(Expr::Text(value.clone()))).collect();
            out.push((start..start + 1, Source::Items(values)));
        } else if held.is_list {
            // This takes a loop.
            self.pauses = true;
            out.push((start..start + held.ids.len(), Source::List(held.ids.clone())));
        } else {
            self.copy(&held.ids, held.ty, start, out);
        }
    }

    /// Checks something, and also returns what has to run before it, instead of leaving that for the statement.
    fn capture<T>(&mut self, check: impl FnOnce(&mut Self) -> Result<T>) -> Result<(Vec<Stmt>, T)> {
        let outside = std::mem::take(&mut self.before);
        let result = check(self);
        let before = std::mem::replace(&mut self.before, outside);
        Ok((before, result?))
    }

    /// A call to one of the functions in `rows.spc`.
    fn row_call(&mut self, name: &str, grid: &Grid, args: Vec<RowArg>, span: Span) -> Stmt {
        let function = self.row_function(name, grid.item);
        let mut values = Vec::new();
        let mut places = vec![
            Place { parts: grid.items.clone(), is_item: false, position: 0 },
            Place { parts: vec![grid.ends], is_item: false, position: 0 },
        ];
        for arg in args {
            match arg {
                RowArg::Value(value) => values.push(value),
                RowArg::List(parts) => {
                    places.push(Place { parts, is_item: false, position: values.len() });
                }
            }
        }
        self.pauses = true;
        self.calls.insert(function.0);
        let caller = self.current.as_ref().map(|current| current.id);
        self.sites.push(Site { caller, function, places: places.clone(), span });
        Stmt::Call(Call { function, args: values, places, before: Vec::new(), passed: Vec::new(), span })
    }

    /// The version of a function in `rows.spc` for lists of lists of these.
    fn row_function(&mut self, name: &str, item: Ty) -> FunctionId {
        self.version(ROWS, name, &name.replace('_', " "), item)
    }

    /// The version of a function in `source` where `T` is this type. The editor and calls know it as `shown`.
    fn version(&mut self, source: &str, name: &str, shown: &str, item: Ty) -> FunctionId {
        self.version_with(source, name, shown, item, None)
    }

    /// The same for a function that also takes a list of keys, which have the type `K`.
    fn version_with(
        &mut self,
        source: &str,
        name: &str,
        shown: &str,
        item: Ty,
        key: Option<Ty>,
    ) -> FunctionId {
        // A list with lists in it has a type of its own, and is not a list of something.
        let is_list = !self.is_list_type(item);
        let kind = if is_list { TakenKind::List } else { TakenKind::Ref };
        let known = self.functions.iter().position(|function| {
            function.in_library
                && function.name == shown
                && function.types[0] == Taken { ty: item, kind }
                && key.is_none_or(|key| function.types[1].ty == key)
        });
        if let Some(id) = known {
            return FunctionId(id);
        }
        let functions = parse(source).expect("the functions for every type are valid");
        let mut function = functions
            .into_iter()
            .find_map(|function| match function {
                ast::Item::Function(function) if function.name.text == name => Some(function),
                _ => None,
            })
            .expect("it is one of them");
        function.name.text = shown.into();
        function.params[0].is_list = is_list;
        // This can be in the middle of another function.
        let types = std::iter::once(("T".into(), item)).chain(key.map(|key| ("K".into(), key))).collect();
        self.apart(types, Vec::new(), (true, false), |checker| {
            let id = checker.declare_function(&function).expect("it is valid");
            checker.body(&function, id).expect("it is valid");
            id
        })
    }

    /// What each part of a variable becomes if it gets a whole list, or a struct with lists in it. Also returns its
    /// type, and whether it is a list of these. Nothing if this is another value. `ty` and `is_list` are the ones that
    /// are written in front of its name.
    /// Checks a value that may not be worked out, or more than once, together with what has to run before it.
    fn apart_value(&mut self, check: impl FnOnce(&mut Self) -> Result<Operand>) -> Result<Operand> {
        let (before, value) = self.capture(check)?;
        Ok(after(before, value))
    }

    /// `condition ? yes : no`. The span is the one of all of it.
    fn choose(
        &mut self,
        condition: &ast::Expr,
        [yes, no]: [&ast::Expr; 2],
        span: Span,
    ) -> Result<(Operand, Ty)> {
        const NO_LISTS: &str = "`? :` cannot choose a list, or anything with a list in it; use an `if`";
        self.check_not_enum(yes)?;
        self.check_not_enum(no)?;
        if self.looks_like_list(yes) || self.looks_like_list(no) {
            return fail(span, NO_LISTS);
        }
        let condition = self.expect(condition, Type::Bool)?;
        let mut check = |side: &ast::Expr| {
            let mut ty = Ty::One(Type::Num);
            let value = self.apart_value(|checker| {
                let (value, found) = checker.value(side)?;
                ty = found;
                Ok(value)
            })?;
            Ok((value, ty))
        };
        let (checked_yes, checked_no) = (check(yes)?, check(no)?);
        let ty = if is_raw_block(yes) { checked_no.1 } else { checked_yes.1 };
        if checked_no.1 != ty && !is_raw_block(no) {
            let (expected, found) = (self.type_name(ty), self.type_name(checked_no.1));
            let message = format!(
                "both values around the `:` need the same type, and this is a {found}, but the first one is a \
                 {expected}"
            );
            return fail(no.span, message);
        }
        if self.has_lists(ty) {
            return fail(span, NO_LISTS);
        }
        if let Some(Expr::Bool(is_yes)) = known(&condition) {
            return Ok((if is_yes { checked_yes.0 } else { checked_no.0 }, ty));
        }
        Ok((switches::choice(condition, checked_yes.0, checked_no.0), ty))
    }

    fn whole(
        &mut self,
        name: &ast::Name,
        ty: Option<Ty>,
        is_list: bool,
        value: &ast::Expr,
    ) -> Result<Option<(Parts, Ty, bool)>> {
        let mut stored = Vec::new();
        if let ast::ExprKind::List(items) = &value.kind {
            let mut table = ty.filter(|ty| !is_list && self.table_item(*ty).is_some());
            if ty.is_none()
                && let Some(first) = items.iter().find(|item| self.looks_like_item(item))
                && let Some((item, _)) = self.shape(first)
            {
                table = Some(self.list_type(item, first.span)?.0);
            }
            if let Some(ty) = table {
                self.store_items(ty, items, value.span, 0, &mut stored)?;
                return Ok(Some((stored, ty, false)));
            }
            let grid = ty.filter(|_| !is_list).and_then(|ty| self.grid_item(ty));
            if grid.is_some() || ty.is_none() && items.iter().any(|item| self.looks_like_list(item)) {
                let ty = self.store_rows(name, grid, items, value.span, 0, &mut stored)?;
                return Ok(Some((stored, ty, false)));
            }
            let (items, ty) = self.list(name, ty, is_list, items, value.span)?;
            return Ok(Some((vec![(0..self.types(ty).len(), Source::Items(items))], ty, true)));
        }
        if let Some(ty) = ty.filter(|_| is_list) {
            self.store_list(value, ty, 0, &mut stored)?;
            return Ok(Some((stored, ty, true)));
        }
        if let Some(ty) = ty.filter(|ty| self.has_lists(*ty)) {
            self.store(value, ty, 0, &mut stored)?;
            return Ok(Some((stored, ty, false)));
        }
        if let ast::ExprKind::Variable(name_of_enum) = &value.kind
            && let Some(index) = self.enum_named(name_of_enum)
        {
            let mut message = format!(
                "`{name_of_enum}` is an enum; use one of its values, as in `{}`",
                self.enum_example(index)
            );
            if ty.is_none() && !name.text.is_empty() {
                message += &format!(
                    ", or write `{name_of_enum}[] {} = {name_of_enum};` for a list with all of them",
                    name.text
                );
            }
            return fail(value.span, message);
        }
        let shape = self.shape(value).filter(|(ty, is_list)| *is_list || self.has_lists(*ty));
        match (shape, ty) {
            (None, _) => Ok(None),
            (Some((found, is_list)), Some(ty)) => {
                let (ty, found) = (self.type_name(ty), self.returned_name(found, is_list));
                let message = format!("expected {ty}, found {found}; write `let {}` to store it", name.text);
                fail(value.span, message)
            }
            (Some((ty, _)), None) if self.is_new_struct(value) => {
                self.store(value, ty, 0, &mut stored)?;
                Ok(Some((stored, ty, false)))
            }
            (Some(_), None) => {
                let held = self.held(value, None)?;
                self.copy_held(&held, 0, &mut stored);
                Ok(Some((stored, held.ty, held.is_list)))
            }
        }
    }

    /// Whether this creates a struct.
    fn is_new_struct(&self, expr: &ast::Expr) -> bool {
        matches!(&expr.kind, ast::ExprKind::Call(call) if self.find_struct(&call.name.text).is_some())
    }

    /// Declares a variable that starts from what `whole` returned.
    fn declare_whole(
        &mut self,
        name: &ast::Name,
        ty: Ty,
        is_list: bool,
        scope: Scope,
        mut stored: Parts,
    ) -> Option<Stmt> {
        let ids = self.declare(&name.text, ty, is_list, scope);
        if let [(_, Source::List(from))] = &stored[..]
            && self.variables[from[0].0].name.starts_with("list ")
            && let Some(Stmt::Call(call)) = self.before.last_mut()
            && let Some(place) = call.places.last_mut()
            && place.parts == *from
        {
            // The row can go into the variable directly.
            place.parts = ids;
            return None;
        }
        if let [(_, Source::Items(items))] = &mut stored[..]
            && is_list
        {
            return Some(Stmt::Fill(ids, std::mem::take(items)));
        }
        Some(store_in(&ids, stored))
    }

    /// The rows of a list of lists. `item` is the type of what is in them, if it is known. Returns the type of the whole.
    fn store_rows(
        &mut self,
        name: &ast::Name,
        mut item: Option<Ty>,
        rows: &[ast::Expr],
        span: Span,
        start: usize,
        out: &mut Parts,
    ) -> Result<Ty> {
        // The items that are written out, or the lists that hold them.
        let mut checked: Vec<std::result::Result<Vec<Operand>, Vec<VarId>>> = Vec::new();
        for row in rows {
            checked.push(match &row.kind {
                ast::ExprKind::List(items) if items.is_empty() => Ok(Vec::new()),
                ast::ExprKind::List(items) => {
                    let (items, found) = self.list(name, item, true, items, row.span)?;
                    item = Some(found);
                    Ok(items)
                }
                _ if self.looks_like_list(row) => {
                    let held = match item {
                        Some(item) => self.held_list(row, item)?,
                        None => self.held(row, None)?,
                    };
                    if !held.is_list {
                        self.check_items(held.ty, row.span)?;
                    }
                    item = Some(held.ty);
                    Err(self.keep(held).ids)
                }
                _ => {
                    // For the error if it has one of its own.
                    let (_, found) = self.value(row)?;
                    let found = self.type_name(found);
                    let message =
                        format!("expected a list, such as `[1, 2]`, found {found}; every row is a list");
                    return fail(row.span, message);
                }
            });
        }
        let Some(item) = item else {
            let message = if name.text.is_empty() {
                "it is not clear what this empty list is for; put it in a variable, as in `num[][] rows = [];`".into()
            } else {
                format!("write down what an empty list is for, as in `num[][] {0} = [];`", name.text)
            };
            return fail(span, message);
        };
        let ty = self.grid_type(item);
        let width = self.types(item).len();
        let mut all = Vec::new();
        let mut ends = Vec::new();
        if checked.iter().all(std::result::Result::is_ok) {
            for row in checked.into_iter().flatten() {
                all.extend(row);
                ends.push(Operand::One(Expr::Number(all.len() as f64)));
            }
            out.push((start..start + width, Source::Items(all)));
            out.push((start + width..start + width + 1, Source::Items(ends)));
            return Ok(ty);
        }
        // Put together one after the other.
        let ids = self.temporary(ty, false);
        let empty = vec![(0..width, Source::Items(all)), (width..width + 1, Source::Items(ends))];
        self.before.push(store_in(&ids, empty));
        let grid = split_grid(item, &ids);
        for row in checked {
            let row = match row {
                Ok(items) => {
                    let ids = self.temporary(item, true);
                    self.before.push(store_in(&ids, vec![(0..width, Source::Items(items))]));
                    ids
                }
                Err(ids) => ids,
            };
            let added = self.row_call("add_row", &grid, vec![RowArg::List(row)], span);
            self.before.push(added);
        }
        self.copy(&ids, ty, start, out);
        Ok(ty)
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
            let mut message = format!("expected {ty}, found a list");
            if !name.text.is_empty() {
                message += &format!("; write `{ty}[] {}` to store it", name.text);
            }
            return fail(span, message);
        }
        let mut checked = Vec::new();
        let mut ty = ty;
        for item in items {
            self.check_not_enum(item)?;
            if self.looks_like_list(item) {
                let message = "an item here cannot be a list; a list can only have lists in it if it is a `num[][]` \
                               (or `str[][]` and so on), and those cannot have any more in them";
                return fail(item.span, message);
            }
            let (value, found) = self.value(item)?;
            let expected = *ty.get_or_insert(found);
            let is_named = [found, expected].iter().any(|ty| !matches!(ty, Ty::One(_)));
            if found != expected && (is_named || is_written_out(&value)) {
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
            None if name.text.is_empty() => fail(
                span,
                "it is not clear what this empty list is for; put it in a variable, as in `num[] list = [];`",
            ),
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
                return fail(path.span(), item_first(&path.text(used), &path.fields[used..]));
            }
            return Ok((lists, ty));
        }
        let name = &path.name;
        let param = self.find_param(&name.text).map(|param| param.ty);
        let Some(ty) = param.or_else(|| self.find_variable(&name.text).map(|binding| binding.ty)) else {
            return fail(name.span, self.missing_variable(&name.text));
        };
        let (_, ty) = self.fields(ty, &path.fields)?;
        fail(path.span(), self.no_list(&path.text(path.fields.len()), ty))
    }

    /// The error for a value of this type where only a list works.
    fn no_list(&self, name: &str, ty: Ty) -> String {
        let hint = match ty {
            Ty::One(Type::Str) => "; the letters of a text cannot change, so put a new text together",
            _ => "",
        };
        format!("`{name}` is not a list{hint}")
    }

    /// The number of an item in the list called `list`.
    fn list_index(&mut self, list: &str, index: &ast::Expr) -> Result<Expr> {
        let checked = self.expect(index, Type::Num)?;
        if matches!(known(&checked), Some(Expr::Number(number)) if number < 0.0) {
            let message =
                format!("the first item is number 0, and the last one is `{list}[length({list}) - 1]`");
            return fail(index.span, message);
        }
        Ok(checked)
    }

    /// The same, and remembers it if it is known. `counted` is the Scratch list with as many items.
    fn item_index(&mut self, counted: VarId, name: &str, index: &ast::Expr) -> Result<Expr> {
        let checked = self.list_index(name, index)?;
        if let Some(Expr::Number(number)) = known(&checked).filter(|_| !self.in_library) {
            self.item_uses.push(ItemUse {
                list: counted,
                // Without the field of its items, if this is only about one.
                name: name.split(". ").next().unwrap_or(name).into(),
                // As Scratch does.
                index: number.floor() as usize,
                span: index.span,
                from_stage: self.from_stage,
            });
        }
        Ok(checked)
    }

    /// Whether the script or the stage has a function with this name, which is then used instead of a built-in one that
    /// is not in the library.
    fn is_replaced(&self, name: &str) -> bool {
        // The functions of the stage do not know the ones that a sprite declares.
        self.functions
            .iter()
            .any(|function| !function.in_library && function.name == name && self.can_see(function))
            || self.is_generic(name)
            || !self.from_stage && !self.in_library && self.declares(name, Kind::Function)
    }

    /// Whether this sends a message with values.
    fn is_send(&self, call: &ast::Call) -> bool {
        let name = call.name.text.as_str();
        call.args.len() > 1 && SEND_FUNCTIONS.contains(&name) && !self.is_replaced(name)
    }

    fn send(&mut self, call: &ast::Call) -> Result<Stmt> {
        let [name, values @ ..] = &call.args[..] else { unreachable!("it has values") };
        let later = format!(
            "the name of a message with values has to be known before anything runs, as in `{}(\"damage\", 5)`",
            call.name.text
        );
        let known = self.known_or_fail(name.span, &later, |checker| checker.value(name))?;
        let (Operand::One(Expr::Text(message)), Ty::One(Type::Str)) = known else {
            return fail(name.span, later);
        };
        let without = ast::Call::new(call.name.clone(), vec![name.clone()], vec![None]);
        let Callee::Function(call) = self.call(&without)? else { unreachable!("it is in the library") };
        let sent = self.sent.len() - 1;
        let mut checked = Vec::new();
        for value in values {
            if self.looks_like_list(value) {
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
        Ok(Stmt::Send { message, values: checked, call })
    }

    fn is_wait(&self, call: &ast::Call) -> bool {
        self.is_built_in(call, WAIT_UNTIL)
    }

    /// Whether this calls a function that is part of the language, and not one of the script with the same name.
    fn is_built_in(&self, call: &ast::Call, name: &str) -> bool {
        call.name.text == name && !self.is_replaced(name)
    }

    /// `print(...)`. Several values have spaces between them.
    fn print(&mut self, call: &ast::Call) -> Result<Stmt> {
        let mut line: Option<Expr> = None;
        for value in &call.args {
            let text = self.as_text(value)?;
            line = Some(match line {
                None => text,
                Some(line) => {
                    let line = Expr::Join(Box::new(line), Box::new(Expr::Text(" ".into())));
                    Expr::Join(Box::new(line), Box::new(text))
                }
            });
        }
        match line {
            Some(line) => Ok(Stmt::Print(line)),
            None => fail(call.name.span, format!("`{PRINT}` needs a value, as in `{PRINT}(score)`")),
        }
    }

    /// `assert(...)`. The text is only worked out if the condition does not hold.
    fn assert(&mut self, call: &ast::Call, span: Span) -> Result<Stmt> {
        let (condition, text) = match &call.args[..] {
            [condition] => (condition, None),
            [condition, text] => (condition, Some(text)),
            _ => {
                let message = format!(
                    "`{ASSERT}` needs a condition, and can have a text for when it does not hold, as in \
                     `{ASSERT}(hp > 0, \"no hp left\")`"
                );
                return fail(call.name.span, message);
            }
        };
        let condition = self.expect(condition, Type::Bool)?;
        let text = text.map(|text| {
            let text = self.apart_value(|checker| checker.as_text(text).map(Operand::One))?;
            Ok(text.one())
        });
        let text = text.transpose()?;
        Ok(Stmt::If(Expr::Not(Box::new(condition)), vec![Stmt::Fail(text, span)], Vec::new()))
    }

    /// Whether this is `show` or `hide`.
    fn is_show(&self, call: &ast::Call) -> bool {
        let name = call.name.text.as_str();
        [SHOW, HIDE].contains(&name) && !self.is_replaced(name)
    }

    /// `show(...)` or `hide(...)`. A struct has a display for each value in it.
    fn show(&mut self, call: &ast::Call) -> Result<Stmt> {
        let name = &call.name.text;
        let has_settings = call.labels.iter().skip(1).any(Option::is_some);
        let [arg, settings @ ..] = &call.args[..] else {
            let mut message = format!("`{name}` needs exactly one variable or list, as in `{name}(score)`");
            message += &format!("; for the sprite itself, use `{name}_sprite()`");
            return fail(call.name.span, message);
        };
        if let Some(label) = call.labels.first().and_then(Option::as_ref) {
            return fail(label.span, "the variable or list comes first, and without a name");
        }
        if !has_settings && let Some(other) = settings.first() {
            let mut message = format!("`{name}` needs exactly one variable or list, as in `{name}(score)`");
            if name == SHOW {
                message += "; to choose its place, use `show(score, x: -230, y: 170)`";
            }
            return fail(other.span, message);
        }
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
        if binding.constant.is_some() {
            let message = format!("`{}` is a constant, which is not a variable in Scratch", variable.text);
            return fail(variable.span, message);
        }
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
        let (range, ty) = self.fields(ty, &path.fields[used..])?;
        let ids = parts[range].to_vec();
        if has_settings {
            let display = self.display(call, &ids, ty)?;
            self.displays.push(DisplayUse {
                variable: ids[0],
                display,
                span: call.name.span,
                from_stage: self.from_stage,
            });
        }
        Ok(Stmt::Show(ids, name == SHOW))
    }

    /// What the names in a `show(...)` say about the display of these variables or lists.
    fn display(&mut self, call: &ast::Call, ids: &[VarId], ty: Ty) -> Result<Display> {
        let shown = text_of(&call.args[0]);
        let is_list = self.variables[ids[0].0].is_list;
        let known_names: &[&str] =
            if is_list { &["x", "y", "width", "height"] } else { &["x", "y", "min", "max", "large"] };
        let mut numbers: BTreeMap<&str, (f64, bool, Span)> = BTreeMap::new();
        let mut is_large = false;
        let mut given = BTreeSet::new();
        for (label, arg) in call.labels.iter().zip(&call.args).skip(1) {
            let Some(label) = label else {
                return fail(arg.span, "this needs a name, as in `show(score, x: -230, y: 170)`");
            };
            let name = label.text.as_str();
            if !known_names.contains(&name) {
                let names: Vec<String> = known_names.iter().map(|name| format!("`{name}`")).collect();
                let what = if is_list { "a list" } else { "a variable" };
                let message = format!("the display of {what} has no `{name}`; it has {}", names.join(", "));
                return fail(label.span, message);
            }
            if !given.insert(name) {
                return fail(label.span, format!("`{name}` already has a value"));
            }
            let later = match name {
                "large" => "this has to be `true` or `false`, and known before anything runs",
                _ => {
                    "this has to be a number that is known before anything runs, because Scratch only shows and hides \
                     a display, and cannot move or change it"
                }
            };
            let (value, _) = self.known_or_fail(arg.span, later, |checker| checker.value(arg))?;
            let number = match value {
                Operand::One(Expr::Bool(large)) if name == "large" => {
                    is_large = large;
                    continue;
                }
                Operand::One(Expr::Number(number)) if name != "large" => number,
                _ => return fail(arg.span, later),
            };
            let has_point = matches!(arg.kind, ast::ExprKind::Number { has_point: true, .. });
            let (from, to) = match name {
                "x" => (-240.0, 240.0),
                "y" => (-180.0, 180.0),
                "width" => (1.0, 480.0),
                "height" => (1.0, 360.0),
                _ => (f64::NEG_INFINITY, f64::INFINITY),
            };
            if number < from || number > to {
                let message = format!(
                    "`{name}` has to be from {} to {}, or the display would not fit on the stage",
                    number_text(from),
                    number_text(to)
                );
                return fail(arg.span, message);
            }
            numbers.insert(name, (number, has_point || number.fract() != 0.0, arg.span));
        }
        if ids.len() > 1 {
            let message = format!(
                "`{shown}` has a display for each value in it, so choose one of them for these settings, as in \
                 `{}`",
                self.variables[ids[0].0].name
            );
            return fail(call.args[0].span, message);
        }
        let pair = |first: &str, second: &str| match (numbers.get(first), numbers.get(second)) {
            (Some((first, ..)), Some((second, ..))) => Ok(Some((*first, *second))),
            (None, None) => Ok(None),
            (Some((.., span)), None) => fail(*span, format!("`{first}` also needs `{second}`")),
            (None, Some((.., span))) => fail(*span, format!("`{second}` also needs `{first}`")),
        };
        let (place, size, limits) = (pair("x", "y")?, pair("width", "height")?, pair("min", "max")?);
        let mut style = if is_large { DisplayStyle::Large } else { DisplayStyle::Normal };
        if let Some((min, max)) = limits {
            let (_, min_has_point, span) = numbers["min"];
            if ty != Ty::One(Type::Num) {
                let ty = self.type_name(ty);
                return fail(span, format!("only a num can have a slider, but `{shown}` is a {ty}"));
            }
            if is_large {
                return fail(span, "a display is either a slider or large");
            }
            if min >= max {
                return fail(span, "`min` has to be smaller than `max`");
            }
            style = DisplayStyle::Slider { min, max, is_whole: !min_has_point && !numbers["max"].1 };
        }
        Ok(Display { place, size, style })
    }

    /// Whether this is one of the functions for lists. They only count as that if they are given one, so scripts can
    /// have their own functions with these names.
    fn is_list_call(&self, call: &ast::Call) -> bool {
        let is_list = |arg: &ast::Expr| {
            arg.path().is_some_and(|path| self.list_at(&path).is_some()) || self.looks_like_list(arg)
        };
        LIST_FUNCTIONS.iter().any(|(name, _)| *name == call.name.text)
            && call.args.first().is_some_and(is_list)
    }

    /// The arguments of a call that is about a list, without the list.
    fn list_args<'c>(&self, call: &'c ast::Call) -> Result<&'c [ast::Expr]> {
        let (first, args) = call.args.split_first().expect("`is_list_call` found a list");
        let (_, params) = LIST_FUNCTIONS.iter().find(|(name, _)| *name == call.name.text).expect("checked");
        if args.len() != params.len() {
            let params: String = params.iter().map(|param| format!(", {param}")).collect();
            let message = format!("write this as `{}({}{params})`", call.name.text, text_of(first));
            return fail(call.name.span, message);
        }
        Ok(args)
    }

    /// The list at this path that a call is about, and the type of its items. If the path leads to a field of the items,
    /// these are the Scratch lists for that field, and its type.
    fn list_of_call(&self, call: &ast::Call, mut list: ast::Path) -> Result<(Vec<VarId>, Ty)> {
        let ListAt { lists, ty, used } = self.list_at(&list).expect("`is_list_call` found a list");
        let span = list.span();
        let fields = list.fields.split_off(used);
        let (range, ty) = self.fields(ty, &fields)?;
        if !fields.is_empty() && !FIELD_FUNCTIONS.contains(&call.name.text.as_str()) {
            let message = format!(
                "`{0}` needs the whole list `{1}`, and not a field of its items; only `contains`, `index_of`, \
                 `sort`, `sum`, `min`, `max` and `join` can take one",
                call.name.text,
                list.text(used)
            );
            return fail(span, message);
        }
        Ok((lists[range].to_vec(), ty))
    }

    /// A call that changes a list.
    fn list_command(&mut self, call: &ast::Call) -> Result<Stmt> {
        let args = self.list_args(call)?;
        let (first, span) = (&call.args[0], call.name.span);
        let name = text_of(first);
        if !["add", "insert", "remove", "clear"].contains(&call.name.text.as_str()) {
            return fail(span, format!("the value of `{}` is not used", call.name.text));
        }
        let list = match &first.kind {
            ast::ExprKind::Item { list, .. } => list.path(),
            _ => first.path(),
        };
        if let Some(path) = list {
            self.check_can_change(&path.name)?;
        }
        let number = |index| RowArg::Value(Operand::One(index));
        if let Some(path) = first.path() {
            let Some((grid, _)) = self.grid_at(&path) else {
                let (lists, ty) = self.list_of_call(call, path)?;
                return Ok(match (call.name.text.as_str(), args) {
                    ("add", [value]) => Stmt::Add(lists, self.expect_any(value, ty)?),
                    ("insert", [index, value]) => {
                        Stmt::Insert(lists, self.list_index(&name, index)?, self.expect_any(value, ty)?)
                    }
                    ("remove", [index]) => {
                        let index = self.item_index(lists[0], &name, index)?;
                        Stmt::Remove(lists, index)
                    }
                    _ => Stmt::Fill(lists, Vec::new()),
                });
            };
            let (function, args) = match (call.name.text.as_str(), args) {
                ("add", [row]) => ("add_row", vec![RowArg::List(self.held_list(row, grid.item)?.ids)]),
                ("insert", [index, row]) => {
                    let index = self.list_index(&name, index)?;
                    ("insert_row", vec![number(index), RowArg::List(self.held_list(row, grid.item)?.ids)])
                }
                ("remove", [index]) => {
                    ("remove_row", vec![number(self.item_index(grid.ends, &name, index)?)])
                }
                _ => {
                    let empty = |ids| Stored { ids, value: Source::Items(Vec::new()) };
                    return Ok(Stmt::Store(vec![empty(grid.items), empty(vec![grid.ends])]));
                }
            };
            return Ok(self.row_call(function, &grid, args, span));
        }
        if let ast::ExprKind::Item { list, index } = &first.kind
            && let Some((grid, _)) = list.path().and_then(|path| self.grid_at(&path))
        {
            let row = number(self.list_index(&text_of(list), index)?);
            let (function, args) = match (call.name.text.as_str(), args) {
                ("add", [value]) => {
                    ("add_to_row", vec![row, RowArg::Value(self.expect_any(value, grid.item)?)])
                }
                ("insert", [index, value]) => {
                    let index = number(self.list_index(&name, index)?);
                    let value = RowArg::Value(self.expect_any(value, grid.item)?);
                    ("insert_into_row", vec![row, index, value])
                }
                ("remove", [index]) => ("remove_from_row", vec![row, number(self.list_index(&name, index)?)]),
                _ => ("clear_row", vec![row]),
            };
            return Ok(self.row_call(function, &grid, args, span));
        }
        let message = format!(
            "`{}` would change a list that nothing else can use; put it in a variable first",
            call.name.text
        );
        fail(first.span, message)
    }

    /// A call that finds something out about a list.
    fn list_value(&mut self, call: &ast::Call) -> Result<(Expr, Type)> {
        let args = self.list_args(call)?;
        let first = &call.args[0];
        match (call.name.text.as_str(), args) {
            ("length", []) => {
                if let ast::ExprKind::Item { list, index } = &first.kind
                    && self.looks_like_grid(list)
                {
                    let (before, length) = self.capture(|checker| {
                        let grid = checker.grid(list, &[index])?;
                        let row = checker.list_index(&text_of(list), index)?;
                        Ok(Expr::RowLength(grid.ends, Box::new(row)))
                    })?;
                    return Ok((after(before, Operand::One(length)).one(), Type::Num));
                }
                if let Some(path) = first.path().filter(|path| self.list_at(path).is_some()) {
                    let (lists, _) = self.list_of_call(call, path)?;
                    let known = self.enum_values(lists[0]).map(|values| Expr::Number(values.len() as f64));
                    return Ok((known.unwrap_or(Expr::Length(lists[0])), Type::Num));
                }
                let (before, held) = self.capture(|checker| checker.held(first, None))?;
                let counted = match self.table_item(held.ty) {
                    Some(_) if !held.is_list => self.counted(held.ty, &held.ids),
                    _ if held.is_list => held.ids[0],
                    _ => *held.ids.last().expect("there is one"),
                };
                let length = Expr::Length(counted);
                Ok((after(before, Operand::One(length)).one(), Type::Num))
            }
            (name @ ("contains" | "index_of"), [value]) => {
                if let Some(example) = self.first_column(first) {
                    let message = format!(
                        "the items of `{0}` have lists in them, so `{name}` cannot compare them; look for the value of \
                         one field, as in `{name}({0}.{example}, ...)`, or use `for (let item in {0}) {{ }}`",
                        text_of(first)
                    );
                    return fail(first.span, message);
                }
                if self.looks_like_grid(first) {
                    let message = format!(
                        "`{name}` looks for one item, but the items of `{}` are lists; go through these with \
                         `for (let row in {0}) {{ }}`",
                        text_of(first)
                    );
                    return fail(first.span, message);
                }
                let (before, (lists, ty)) = self.capture(|checker| {
                    if let Some(path) = first.path() {
                        return checker.list_of_call(call, path);
                    }
                    let held = checker.held(first, None)?;
                    let held = if has_call(value) { checker.keep(held) } else { held };
                    Ok((held.ids, held.ty))
                })?;
                let value = self.expect_any(value, ty)?;
                if name == "index_of"
                    && let (Ty::Enum(index), Operand::One(value)) = (ty, &value)
                    && lists[0] == self.enum_lists[index]
                {
                    return Ok((self.enum_position(index, value.clone()), Type::Num));
                }
                let is_exact = match (&value, ty, &self.types(ty)[..]) {
                    (_, Ty::Enum(_), _) => false,
                    (Operand::One(value), _, [Type::Str]) => may_be_number(value) || !has_no_case(value),
                    (_, _, [ty]) => *ty == Type::Str,
                    _ => true,
                };
                let search = if is_exact {
                    // This takes a loop.
                    self.pauses = true;
                    Search::Exact
                } else {
                    Search::Scratch
                };
                let (found, ty) = match name {
                    "contains" => (Expr::Contains(lists, Box::new(value), search), Type::Bool),
                    _ => (Expr::IndexOf(lists, Box::new(value), search), Type::Num),
                };
                Ok((after(before, Operand::One(found)).one(), ty))
            }
            _ => fail(call.name.span, format!("`{}` does not return a value", call.name.text)),
        }
    }

    /// The value of a variable whose type is written out.
    fn declared_value(&mut self, name: &ast::Name, ty: Ty, value: &ast::Expr) -> Result<Operand> {
        use ast::ExprKind::{Bool, Number, Text};
        if let Ty::One(ty) = ty
            && matches!(value.kind, Number { .. } | Text(_) | Bool(_))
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
        if let Ty::One(ty) = expected {
            return self.expect(expr, ty).map(Operand::One);
        }
        let (checked, found) = self.value(expr)?;
        if found == expected { Ok(checked) } else { self.wrong_type(expr, expected, found) }
    }

    /// The error for a value of another type where this struct or enum is needed.
    fn wrong_type<T>(&self, expr: &ast::Expr, expected: Ty, found: Ty) -> Result<T> {
        let mut message = format!("expected {}, found {}", self.type_name(expected), self.type_name(found));
        match expected {
            Ty::Struct(index) if self.struct_index(expected).is_some() && matches!(found, Ty::One(_)) => {
                message += &format!("; create one, as in `{}`", self.example(index));
            }
            Ty::Enum(index) => {
                message += &format!("; use one of its values, as in `{}`", self.enum_example(index))
            }
            _ => {}
        }
        fail(expr.span, message)
    }

    fn enum_example(&self, index: usize) -> String {
        let Enum { name, values, .. } = &self.enums[index];
        format!("{name}.{}", values[0])
    }

    fn expect(&mut self, expr: &ast::Expr, expected: Type) -> Result<Expr> {
        let value = self.value(expr)?;
        self.expected(expr, value, expected)
    }

    /// The same if `expr` is checked already, and turned into `value`.
    fn expected(&self, expr: &ast::Expr, value: (Operand, Ty), expected: Type) -> Result<Expr> {
        match value {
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
        if matches!(ty, Ty::Enum(_)) {
            let is_text = expected == Some(Type::Str);
            return if is_text { "; use `str(...)` to turn it into text".into() } else { String::new() };
        }
        let Some(index) = self.struct_index(ty) else { return String::new() };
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
                let what = match ty {
                    Ty::Enum(_) => " is an enum, which",
                    _ if self.struct_index(ty).is_some() => " is a struct, which",
                    _ => "",
                };
                let hint =
                    if matches!(ty, Ty::Enum(_)) { "; use `str(...)` to turn it into text" } else { &hint };
                fail(expr.span, format!("a {name}{what} cannot be used here{hint}"))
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
            ExprKind::Number { value, .. } => (Expr::Number(*value), Type::Num),
            ExprKind::Text(value) => (Expr::Text(value.clone()), Type::Str),
            ExprKind::Bool(value) => (Expr::Bool(*value), Type::Bool),
            ExprKind::Variable(name) => return self.named_value(name, expr.span),
            ExprKind::Field { object, field } => {
                self.check_item_first(expr)?;
                if let Some(path) = expr.path()
                    && let Some(variables) = self.sprite_named(&path.name.text)
                {
                    if self.scope() == Scope::TopLevel {
                        let message = "this has to be known before anything runs, and the variables of a sprite are \
                                       not; set it in `on started { }`";
                        return fail(expr.span, message);
                    }
                    return self.sprite_variable(&path, variables);
                }
                if let ExprKind::Variable(name) = &object.kind
                    && let Some(index) = self.enum_named(name)
                {
                    let Enum { name, values, .. } = &self.enums[index];
                    if !values.contains(&field.text) {
                        let values: Vec<String> = values.iter().map(|value| format!("`{value}`")).collect();
                        let message = format!(
                            "`{name}` has no value `{}`; it has {}",
                            field.text,
                            values.join(" and ")
                        );
                        return fail(field.span, message);
                    }
                    return Ok((Operand::One(Expr::Text(field.text.clone())), Ty::Enum(index)));
                }
                if let Some((ListAt { used, .. }, path)) =
                    object.path().and_then(|path| self.list_at(&path).map(|at| (at, path)))
                    && used == path.fields.len()
                {
                    return fail(expr.span, item_first(&path.text(used), std::slice::from_ref(field)));
                }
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
                return fail(expr.span, "a whole list cannot be used here");
            }
            ExprKind::Item { list, index } => return self.item(list, index, expr.span),
            ExprKind::Call(call) => {
                if self.find_struct(&call.name.text).is_some() {
                    let index = self.created_struct(call)?;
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
                if let Some(index) = self.enum_called(call) {
                    return Ok((self.enum_value(call, index)?, Ty::Enum(index)));
                }
                if self.is_list_call(call) {
                    let (value, ty) = self.list_value(call)?;
                    return Ok((Operand::One(value), Ty::One(ty)));
                }
                if let Some((value, ty)) = self.built_in(call)? {
                    return Ok((Operand::One(value), Ty::One(ty)));
                }
                let (returns, returns_list, callee) = match self.call(call)? {
                    Callee::Function(checked) => {
                        let Function { returns, returns_list, .. } = self.functions[checked.function.0];
                        (returns, returns_list, Callee::Function(checked))
                    }
                    callee => match call.name.text.as_str() {
                        HOOK_VOID => (None, false, callee),
                        HOOK_RETURN => (Some(Ty::One(Type::Num)), false, callee),
                        // `contains`, if it only takes one block.
                        _ => (Some(Ty::One(Type::Bool)), false, callee),
                    },
                };
                let Some(returns) = returns else {
                    return fail(expr.span, format!("`{}` does not return a value", call.name.text));
                };
                if returns_list {
                    return fail(expr.span, not_a_value(&text_of(expr)));
                }
                let value = match (callee, returns) {
                    (Callee::Hook(hook), _) => Operand::One(Expr::Hook(hook)),
                    (Callee::Function(call), _) if self.has_lists(returns) => {
                        let ids = self.returned(returns, false);
                        let value = Box::new(StructValue::Variables(ids));
                        Operand::Struct(StructValue::After(vec![Stmt::Call(call)], value))
                    }
                    (Callee::Function(call), Ty::Struct(_)) => Operand::Struct(StructValue::Call(call)),
                    (Callee::Function(call), _) => Operand::One(Expr::Call(call)),
                };
                return Ok((value, returns));
            }
            ExprKind::Negate(operand) => {
                (Expr::Negate(Box::new(self.expect(operand, Type::Num)?)), Type::Num)
            }
            ExprKind::Default(value, file) => {
                // In a function of the stage, all of it is from there.
                let file = File { from_stage: file.from_stage || self.file().from_stage, ..*file };
                return self
                    .in_file(file, |checker| checker.seeing_constants(|checker| checker.value(value)));
            }
            ExprKind::Not(operand) => (Expr::Not(Box::new(self.expect(operand, Type::Bool)?)), Type::Bool),
            ExprKind::Choose { condition, yes, no } => return self.choose(condition, [yes, no], expr.span),
            ExprKind::Switch { value, cases, otherwise } => {
                return self.switch_value(value, cases, otherwise.as_deref(), expr.span);
            }
            ExprKind::Nothing => unreachable!("only declarations have this"),
            ExprKind::Binary { op, left, right } => {
                if matches!(op, BinaryOp::Equal | BinaryOp::NotEqual) {
                    (self.equality(*op, left, right)?, Type::Bool)
                } else if *op == BinaryOp::Add {
                    self.sum(left, right)?
                } else if op.is_order() {
                    (self.order(*op, left, right, expr.span)?, Type::Bool)
                } else {
                    let (left, right, result) = self.operands(*op, left, right)?;
                    (Expr::Binary(*op, Box::new(left), Box::new(right)), result)
                }
            }
        };
        Ok((Operand::One(value), Ty::One(ty)))
    }

    /// The variables of the sprite with this name, unless the script has something else that is called like that.
    fn sprite_named(&self, name: &str) -> Option<&'_ Option<BTreeMap<String, Readable>>> {
        let is_taken = self.find_param(name).is_some()
            || self.find_variable(name).is_some()
            || self.find_enum(name).is_some()
            || self.find_struct(name).is_some()
            || self.declares(name, Kind::Variable)
            || self.declares(name, Kind::Constant);
        self.sprites.known.get(name).filter(|_| !is_taken)
    }

    /// `sprite.variable`, or a field of that. Clones have their own values, so this is the one of the sprite itself.
    fn sprite_variable(
        &self,
        path: &ast::Path,
        variables: &Option<BTreeMap<String, Readable>>,
    ) -> Result<(Operand, Ty)> {
        let sprite = &path.name.text;
        let Some(variables) = variables else {
            let message =
                format!("the variables of `{sprite}` are not known, because its script has an error");
            return fail(path.name.span, message);
        };
        let (variable, fields) = path.fields.split_first().expect("the parser wants a field");
        let Some(mut found) = variables.get(&variable.text) else {
            let known = variables.iter().filter(|(_, readable)| !matches!(readable, Readable::Private));
            let known: Vec<String> = known.map(|(name, _)| format!("`{name}`")).collect();
            let known = if known.is_empty() { "nothing".into() } else { known.join(" and ") };
            let message = format!(
                "`{sprite}` has no variable `{}`; outside every `{{ }}`, it declares {known}",
                variable.text
            );
            return fail(variable.span, message);
        };
        if matches!(found, Readable::Private) {
            return fail(variable.span, only_elsewhere(&variable.text));
        }
        if let Readable::Constant(ty, value) = found {
            let (range, field) = self.fields(self.type_of_shared(ty), fields)?;
            let value = match value.clone() {
                Operand::Struct(value) if !fields.is_empty() => part(value, range, field),
                value => value,
            };
            return Ok((value, field));
        }
        for (index, field) in fields.iter().enumerate() {
            let shown = path.text(index + 1);
            let Readable::Struct { fields: known, .. } = found else {
                return match found {
                    Readable::List => fail(path.span(), only_single_values(&shown)),
                    _ => fail(
                        field.span,
                        format!("`{shown}` has no fields, so `.{}` cannot be used on it", field.text),
                    ),
                };
            };
            let Some((_, next)) = known.iter().find(|(name, _)| *name == field.text) else {
                let names: Vec<String> = known.iter().map(|(name, _)| format!("`{name}`")).collect();
                let message =
                    format!("`{shown}` has no field `{}`; it has {}", field.text, names.join(" and "));
                return fail(field.span, message);
            };
            found = next;
        }
        self.read_from_sprite(path, &path.text(path.fields.len()), found)
    }

    /// A value of another sprite. `shown` is how to write it, and `path` is what the script uses of it.
    fn read_from_sprite(&self, path: &ast::Path, shown: &str, readable: &Readable) -> Result<(Operand, Ty)> {
        let sprite = &path.name.text;
        let ty = match readable {
            Readable::Value(ty) => *ty,
            Readable::Constant(..) | Readable::Private => unreachable!("fields are never one of these"),
            Readable::List => return fail(path.span(), only_single_values(shown)),
            Readable::OwnEnum(name) => {
                let message = format!(
                    "only `{sprite}` knows the enum `{name}`; declare it in the stage's script, where every sprite can \
                     use it"
                );
                return fail(path.span(), message);
            }
            Readable::Struct { name, ty: None, .. } => {
                let message = format!(
                    "only `{sprite}` knows the struct `{name}`; use one of its fields, or declare it in the stage's \
                     script, where every sprite can use it"
                );
                return fail(path.span(), message);
            }
            Readable::Struct { ty: Some(ty), fields, .. } => {
                let mut values = Vec::new();
                for (name, field) in fields {
                    values.push(self.read_from_sprite(path, &format!("{shown}.{name}"), field)?.0);
                }
                let order = (0..values.len()).collect();
                return Ok((Operand::Struct(StructValue::New(values, order)), self.type_of_shared(ty)));
            }
        };
        let written = &shown[sprite.len() + 1..];
        let renamed = self.sprites.renamed.get(sprite).and_then(|names| names.get(written));
        let name = renamed.map_or(written, String::as_str);
        if ["direction", "size", "volume"].contains(&name) {
            let message = format!(
                "in Scratch, `{name}` is something that every sprite has, which hides this variable; give it another \
                 name, or use `{name}_of(\"{sprite}\")` for the {name} itself"
            );
            return fail(path.span(), message);
        }
        let text = |text: &str| Expr::Text(text.into());
        let slot = |key: &str, kind, value| Slot { key: key.into(), kind, is_number: false, value };
        let slots = vec![
            slot("PROPERTY", SlotKind::Field(BTreeSet::from([name.to_owned()])), text(name)),
            slot("OBJECT", SlotKind::Menu("sensing_of_object_menu".into(), BTreeSet::new()), text(sprite)),
        ];
        let value = Expr::Hook(Hook { opcode: "sensing_of".into(), slots });
        // Only some blocks fit into a condition, and this is not one of them.
        let value = match ty {
            Ty::One(Type::Bool) => Expr::Binary(BinaryOp::Equal, Box::new(value), Box::new(text("true"))),
            _ => value,
        };
        Ok((Operand::One(value), ty))
    }

    /// An item of a list, or of a list in one.
    fn item(&mut self, list: &ast::Expr, index: &ast::Expr, span: Span) -> Result<(Operand, Ty)> {
        if self.shape(list).is_some_and(|(ty, is_list)| !is_list && self.table_item(ty).is_some()) {
            let kind = ast::ExprKind::Item { list: Box::new(list.clone()), index: Box::new(index.clone()) };
            let item = self.item_value(&ast::Expr { kind, span, depth: 0 })?;
            return Ok(item.expect("it has one"));
        }
        if self.looks_like_grid(list) {
            return fail(span, not_a_value(&format!("{}[...]", text_of(list))));
        }
        if let ast::ExprKind::Item { list: grid, index: row } = &list.kind
            && self.looks_like_grid(grid)
        {
            let (before, (grid, index)) = self.capture(|checker| {
                let checked = checker.grid(grid, &[row, index])?;
                let index = checker.cell(&checked, &text_of(grid), row, index)?;
                Ok((checked, index))
            })?;
            return Ok((after(before, item_of(&grid.items, Box::new(index), grid.item)), grid.item));
        }
        if let Some(path) = list.path()
            && self.list_at(&path).is_some()
        {
            let (lists, ty) = self.list_variable(&path)?;
            let index = self.item_index(lists[0], &text_of(list), index)?;
            if let Some(values) = self.enum_values(lists[0])
                && let Some(Expr::Number(number)) = known(&index)
                && let Some(value) = values.get(number.floor() as usize)
            {
                return Ok((Operand::One(Expr::Text(value.clone())), ty));
            }
            return Ok((item_of(&lists, Box::new(index), ty), ty));
        }
        if !self.looks_like_list(list) {
            let (text, ty) = match self.value(list)? {
                (Operand::One(text), ty) if ty == Ty::One(Type::Str) => (text, ty),
                (_, ty) => return fail(list.span, self.no_list(&text_of(list), ty)),
            };
            let index = self.list_index(&text_of(list), index)?;
            // Scratch counts letters from 1.
            let place = Expr::Binary(BinaryOp::Add, Box::new(index), Box::new(Expr::Number(1.0)));
            return Ok((Operand::One(letter(known(&place).unwrap_or(place), text)), ty));
        }
        let (before, held) = self.capture(|checker| {
            let held = checker.held(list, None)?;
            Ok(if has_call(index) { checker.keep(held) } else { held })
        })?;
        let index = Box::new(self.item_index(held.ids[0], &text_of(list), index)?);
        Ok((after(before, item_of(&held.ids, index, held.ty)), held.ty))
    }

    /// The enum with this name, unless a variable hides it.
    fn enum_named(&self, name: &str) -> Option<usize> {
        self.enum_type(name).filter(|_| self.find_param(name).is_none() && self.find_variable(name).is_none())
    }

    /// The enum that this name of a type means, which can be one like `T` in a function for every type.
    fn enum_type(&self, name: &str) -> Option<usize> {
        match self.type_names.iter().find(|(other, _)| other == name) {
            Some((_, Ty::Enum(index))) => Some(*index),
            Some(_) => None,
            None => self.find_enum(name),
        }
    }

    /// Fails if this is the name of an enum, where one of its values is meant.
    fn check_not_enum(&self, expr: &ast::Expr) -> Result<()> {
        match &expr.kind {
            ast::ExprKind::Variable(name) if self.enum_named(name).is_some() => {
                fail(expr.span, self.missing_variable(name))
            }
            _ => Ok(()),
        }
    }

    /// Whether this calls a function that is not part of the language.
    fn is_own_call(&self, call: &ast::Call) -> bool {
        let name = call.name.text.as_str();
        self.find_struct(name).is_none()
            && !self.is_list_call(call)
            && (name == SLICE
                || self.is_generic(name)
                || self.functions.iter().any(|function| function.name == name))
    }

    /// The value of a parameter or variable.
    fn named_value(&self, name: &str, span: Span) -> Result<(Operand, Ty)> {
        if let Some(&Param { ty, start, .. }) = self.find_param(name) {
            return Ok((param_value(ty, start..start + self.types(ty).len()), ty));
        }
        let Some(binding) = self.find_variable(name) else {
            return fail(span, self.missing_variable(name));
        };
        if let Some(constant) = &binding.constant {
            return Ok((constant.clone(), binding.ty));
        }
        if binding.is_list {
            return fail(span, not_a_value(name));
        }
        Ok((variables(&binding.parts, binding.ty), binding.ty))
    }

    /// What a variable that cannot have lists in it starts from if nothing is written.
    fn nothing(&mut self, ty: Ty) -> Result<Operand> {
        let index = match ty {
            Ty::One(Type::Num) => return Ok(Operand::One(Expr::Number(0.0))),
            Ty::One(Type::Str) => return Ok(Operand::One(Expr::Text(String::new()))),
            Ty::One(Type::Bool) => return Ok(Operand::One(Expr::Bool(false))),
            Ty::Enum(index) => return Ok(Operand::One(Expr::Text(self.enums[index].values[0].clone()))),
            Ty::Struct(index) => index,
        };
        self.created.insert(index);
        let file = self.structs[index].home.file;
        let mut values = Vec::new();
        for Field { ty, default, .. } in self.structs[index].fields.clone() {
            values.push(match &default {
                Some(default) => self.in_file(file, |checker| {
                    checker.seeing_constants(|checker| checker.expect_any(default, ty))
                })?,
                None => self.nothing(ty)?,
            });
        }
        let order = (0..values.len()).collect();
        Ok(Operand::Struct(StructValue::New(values, order)))
    }

    /// The same for a list, or a struct with lists in it. Adds what each part of it becomes.
    fn store_nothing(
        &mut self,
        ty: Ty,
        is_list: bool,
        span: Span,
        start: usize,
        out: &mut Parts,
    ) -> Result<()> {
        let range = start..start + self.types(ty).len();
        if is_list {
            out.push((range, Source::Items(Vec::new())));
            return Ok(());
        }
        if self.is_list_type(ty) {
            let empty = ast::Expr { kind: ast::ExprKind::List(Vec::new()), span, depth: 0 };
            return self.store(&empty, ty, start, out);
        }
        let index = match ty {
            Ty::Struct(index) if self.has_lists(ty) => index,
            _ => {
                let value = self.nothing(ty)?;
                out.push((range, Source::Value(value)));
                return Ok(());
            }
        };
        self.created.insert(index);
        let file = self.structs[index].home.file;
        let mut start = start;
        for Field { ty, is_list, default, .. } in self.structs[index].fields.clone() {
            match &default {
                Some(default) => self.in_file(file, |checker| {
                    checker.seeing_constants(|checker| match is_list {
                        true => checker.store_list(default, ty, start, out),
                        false => checker.store(default, ty, start, out),
                    })
                })?,
                None => self.store_nothing(ty, is_list, span, start, out)?,
            }
            start += self.types(ty).len();
        }
        Ok(())
    }

    /// `Name(...)`, with a value for each field that needs one. Values with the name of a field in front come last.
    fn new_struct(&mut self, call: &ast::Call, index: usize) -> Result<Operand> {
        let mut values: Vec<Option<Operand>> = self.structs[index].fields.iter().map(|_| None).collect();
        let mut order = Vec::new();
        let file = self.structs[index].home.file;
        for (field, value) in self.new_fields(call, index)? {
            let ty = self.structs[index].fields[field].ty;
            values[field] = Some(match &value {
                Cow::Borrowed(value) => self.expect_any(value, ty)?,
                Cow::Owned(default) => self.in_file(file, |checker| {
                    checker.seeing_constants(|checker| checker.expect_any(default, ty))
                })?,
            });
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
        self.check_types(call)?;
        let (name, fields) = (self.short_name(index), &self.structs[index].fields);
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
        if self.table_item(ty).is_some()
            && let ast::ExprKind::List(items) = &expr.kind
        {
            return self.store_items(ty, items, expr.span, start, out);
        }
        if let Some(item) = self.grid_item(ty) {
            if let ast::ExprKind::List(rows) = &expr.kind {
                let name = ast::Name { text: String::new(), span: expr.span };
                self.store_rows(&name, Some(item), rows, expr.span, start, out)?;
                return Ok(());
            }
            if let Some((found, true)) = self.shape(expr) {
                let (expected, found) = (self.type_name(ty), self.returned_name(found, true));
                return fail(expr.span, format!("expected {expected}, found {found}"));
            }
        }
        let index = match ty {
            Ty::Struct(index) if self.has_lists(ty) => index,
            _ => {
                let value = self.expect_any(expr, ty)?;
                out.push((start..start + self.types(ty).len(), Source::Value(value)));
                return Ok(());
            }
        };
        if let ast::ExprKind::Call(call) = &expr.kind
            && self.struct_of(call) == Some(index)
        {
            for (field, value) in self.new_fields(call, index)? {
                let fields = &self.structs[index].fields;
                let before: usize = fields[..field].iter().map(|field| self.types(field.ty).len()).sum();
                let Field { ty, is_list, .. } = fields[field];
                let first = out.len();
                let mut store = |checker: &mut Self| match is_list {
                    true => checker.store_list(&value, ty, start + before, out),
                    false => checker.store(&value, ty, start + before, out),
                };
                match &value {
                    Cow::Borrowed(_) => store(self)?,
                    Cow::Owned(_) => {
                        let file = self.structs[index].home.file;
                        self.in_file(file, |checker| checker.seeing_constants(store))?;
                    }
                }
                self.keep_parts(&mut out[first..], ty, is_list);
            }
            return Ok(());
        }
        let (value, found) = self.value(expr)?;
        if let Operand::Struct(value) = value
            && found == ty
            && let Some(ids) = self.unwrap(value)
        {
            self.copy(&ids, ty, start, out);
            return Ok(());
        }
        self.wrong_type(expr, ty, found)
    }

    /// Makes sure that calls for the other fields of a struct do not change what a function returned for this one, which
    /// has these parts.
    fn keep_parts(&mut self, parts: &mut [(Range<usize>, Source)], ty: Ty, is_list: bool) {
        let is_returned = |id: &VarId| self.variables[id.0].scope == Scope::Returned;
        let from_call = parts.iter().any(|(_, source)| match source {
            Source::List(lists) => is_returned(&lists[0]),
            Source::Value(Operand::One(Expr::Variable(id))) => is_returned(id),
            Source::Value(Operand::Struct(StructValue::Variables(ids))) => is_returned(&ids[0]),
            _ => false,
        });
        if !from_call {
            return;
        }
        let ids = self.temporary(ty, is_list);
        let first = parts[0].0.start;
        let mut stored = Vec::new();
        for (range, source) in parts {
            let ids = &ids[range.start - first..range.end - first];
            let kept = match source {
                Source::Value(Operand::Struct(_)) => {
                    Source::Value(Operand::Struct(StructValue::Variables(ids.to_vec())))
                }
                Source::Value(Operand::One(_)) => Source::Value(Operand::One(Expr::Variable(ids[0]))),
                Source::List(_) | Source::Items(_) => Source::List(ids.to_vec()),
            };
            stored.push(Stored { ids: ids.to_vec(), value: std::mem::replace(source, kept) });
        }
        self.before.push(Stmt::Store(stored));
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
        let held = self.held_list(expr, ty)?;
        self.copy_held(&held, start, out);
        Ok(())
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

    /// Fails if a call to something that has no parameters has names in it.
    fn check_labels(&self, call: &ast::Call) -> Result<()> {
        self.check_types(call)?;
        let Some(label) = call.labels.iter().flatten().next() else { return Ok(()) };
        let name = call.name.text.as_str();
        let is_built_in = self.is_list_call(call)
            || self.enum_called(call).is_some()
            || self.is_wait(call)
            || self.is_show(call) && name == HIDE
            || self.is_built_in(call, PRINT)
            || self.is_built_in(call, ASSERT)
            || self.is_send(call)
            || self.is_create_clone(call)
            || ["num", "str", "is_num", HOOK_VOID, HOOK_RETURN].contains(&name);
        if !is_built_in {
            return Ok(());
        }
        fail(label.span, format!("`{name}` is a part of the language, which takes its values without names"))
    }

    /// `==` or `!=`. Two texts are only equal if they are exactly the same, though Scratch would say that "07" is "7"
    /// and "A" is "a". Two structs are equal if all of their values are.
    fn equality(&mut self, op: BinaryOp, left: &ast::Expr, right: &ast::Expr) -> Result<Expr> {
        for side in [left, right] {
            self.check_not_enum(side)?;
            if self.looks_like_list(side) {
                return fail(side.span, "a list cannot be compared; compare its items, one by one");
            }
        }
        let (checked_left, checked_right) = (self.value(left)?, self.value(right)?);
        self.same(op, (left, checked_left), (right, checked_right))
    }

    /// The same for two values that are checked already.
    fn same(
        &mut self,
        op: BinaryOp,
        (left, checked_left): (&ast::Expr, (Operand, Ty)),
        (right, checked_right): (&ast::Expr, (Operand, Ty)),
    ) -> Result<Expr> {
        let (left_span, right_span) = (left.span, right.span);
        let (checked_left, checked_right, left_type, right_type) = match (checked_left, checked_right) {
            // Scratch's own way is right, because no two values only differ in upper and lower case.
            ((Operand::One(left), Ty::Enum(index)), (Operand::One(right), Ty::Enum(other)))
                if index == other =>
            {
                return Ok(Expr::Binary(op, Box::new(left), Box::new(right)));
            }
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
                    (Ty::Enum(index), Ty::One(_)) | (Ty::One(_), Ty::Enum(index)) => {
                        format!("; use one of its values, as in `{}`", self.enum_example(index))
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

    /// `<`, `>`, `<=` or `>=`, which compares two numbers, two texts by the alphabet, or two values of an enum by their
    /// places in it.
    fn order(&mut self, op: BinaryOp, left: &ast::Expr, right: &ast::Expr, span: Span) -> Result<Expr> {
        if matches!(left.kind, ast::ExprKind::Binary { op, .. } if op.is_order()) {
            let message = "comparisons cannot be chained; to check a range, write `a < x && x < b`";
            return fail(span, message);
        }
        let (checked_left, checked_right) = (self.value(left)?, self.value(right)?);
        let text = Ty::One(Type::Str);
        let (left, right) = match (checked_left, checked_right) {
            ((Operand::One(left), Ty::Enum(index)), (Operand::One(right), Ty::Enum(other)))
                if index == other =>
            {
                (self.enum_position(index, left), self.enum_position(index, right))
            }
            ((_, left_type), (_, right_type))
                if [left_type, right_type].iter().any(|ty| matches!(ty, Ty::Enum(_))) =>
            {
                let (left_type, right_type) = (self.type_name(left_type), self.type_name(right_type));
                return fail(span, format!("a {left_type} and a {right_type} cannot be compared"));
            }
            ((Operand::One(left), left_type), (Operand::One(right), right_type))
                if left_type == text && right_type == text =>
            {
                // With this letter in front, Scratch never compares the texts as numbers.
                let as_text = |value| Expr::Join(Box::new(Expr::Text("x".into())), Box::new(value));
                (as_text(left), as_text(right))
            }
            (checked_left, checked_right) => (
                self.expected(left, checked_left, Type::Num)?,
                self.expected(right, checked_right, Type::Num)?,
            ),
        };
        Ok(Expr::Binary(op, Box::new(left), Box::new(right)))
    }

    /// Checks both sides of an operator that calculates, or of `&&` and `||`. Also returns the type of the result.
    fn operands(&mut self, op: BinaryOp, left: &ast::Expr, right: &ast::Expr) -> Result<(Expr, Expr, Type)> {
        use BinaryOp::{And, Divide, Modulo, Multiply, Or, Subtract};
        let (operands, result) = match op {
            Subtract | Multiply | Divide | Modulo => (Type::Num, Type::Num),
            And | Or => (Type::Bool, Type::Bool),
            _ => unreachable!("`sum`, `equality` and `order` check these"),
        };
        Ok((self.expect(left, operands)?, self.expect(right, operands)?, result))
    }

    /// Checks a call to a function that is part of the language. Returns nothing for any other call.
    fn built_in(&mut self, call: &ast::Call) -> Result<Option<(Expr, Type)>> {
        let name = call.name.text.as_str();
        let is_command = self.is_show(call)
            || self.is_send(call)
            || [WAIT_UNTIL, PRINT, ASSERT].iter().any(|name| self.is_built_in(call, name));
        if is_command {
            return fail(call.name.span, format!("`{name}` does not return a value"));
        }
        if !matches!(
            name,
            "num" | "str" | "is_num" | PLACE_IN_ALPHABET | LOWER_LETTER | UPPER_LETTER | AS_WRITTEN
        ) {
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
        if name == "str" && self.looks_like_list(arg) {
            return Ok(Some((self.list_text(arg)?, Type::Str)));
        }
        let value = self.value(arg)?;
        let value = match value {
            (Operand::Struct(value), ty) if name == "str" || name == AS_WRITTEN => {
                return Ok(Some((self.struct_text(value, ty, arg.span)?, Type::Str)));
            }
            (Operand::One(value), ty) if name == AS_WRITTEN => {
                let [before, after] = self.around(ty).map(|text| Box::new(Expr::Text(text)));
                let is_plain = matches!(ty, Ty::One(Type::Num | Type::Bool));
                let written = Expr::Join(before, Box::new(Expr::Join(Box::new(value.clone()), after)));
                return Ok(Some((if is_plain { value } else { written }, Type::Str)));
            }
            (Operand::One(value), Ty::Enum(_)) if name == "str" => return Ok(Some((value, Type::Str))),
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

    /// The function that a call with values of these types means. The ones for a single type come first.
    fn called_function(
        &mut self,
        name: &ast::Name,
        types: &[Taken],
    ) -> Result<std::result::Result<Option<FunctionId>, Vec<FunctionId>>> {
        let found = self.fitting_function(&name.text, types);
        let first = match &found {
            Ok(found) => *found,
            Err(fitting) => fitting.first().copied(),
        };
        let first = first.map(|id| &self.functions[id.0]);
        // Private ones come before the others, then the ones of this script, and then the ones of the stage.
        let rank = |home: Home, from_stage: bool| (home.is_private, !from_stage);
        let least = first.filter(|first| !first.in_library).map(|first| rank(first.home, first.from_stage));
        let comes_first =
            |generic: &Generic| least.is_none_or(|least| rank(generic.home(), generic.from_stage) > least);
        let version = self.generic_version(&name.text, types, name.span, comes_first)?;
        Ok(if version.is_some() { Ok(version) } else { found })
    }

    /// Whether there is no function with this name at all, whatever it takes.
    fn is_unknown_function(&self, name: &str) -> bool {
        let mut built_in = LIST_FUNCTIONS.iter().chain(&GENERIC_FUNCTIONS);
        !built_in.any(|(other, _)| *other == name)
            && !self.is_generic(name)
            && !self.functions.iter().any(|function| function.name == name && self.can_see(function))
    }

    /// Whether a call to this function can look at one field of all items in a list. Functions of the script could change
    /// the list, so they need all of it.
    fn reads_fields(&self, name: &str) -> bool {
        FIELD_READERS.contains(&name) && !self.is_replaced(name)
    }

    /// If this is a field of all items in a list, as in `enemies.hp`, the Scratch lists for the items and for the field,
    /// and the type of the field.
    #[expect(clippy::type_complexity)]
    fn field_of_items(&self, expr: &ast::Expr) -> Result<Option<((Vec<VarId>, Ty), Vec<VarId>, Ty)>> {
        let Some(path) = expr.path() else { return Ok(None) };
        let Some(ListAt { lists, ty, used }) = self.list_at(&path) else { return Ok(None) };
        if used == path.fields.len() {
            return Ok(None);
        }
        let (range, field) = self.fields(ty, &path.fields[used..])?;
        let keys = lists[range].to_vec();
        Ok(Some(((lists, ty), keys, field)))
    }

    /// `sort(list.field)`, which sorts all of the list by that field. Nothing if `expr` is something else.
    fn sort_by_field(&mut self, expr: &ast::Expr, span: Span) -> Result<Option<Call>> {
        let mut object = expr;
        while let ast::ExprKind::Field { object: inner, .. } = &object.kind {
            if self.first_column(inner).is_some() {
                let list = text_of(inner);
                let message =
                    format!("`{SORT}` cannot move the items of `{list}`, because they have lists in them");
                return fail(expr.span, message);
            }
            object = inner;
        }
        let Some(((lists, item), keys, ty)) = self.field_of_items(expr)? else { return Ok(None) };
        self.check_can_change(&expr.path().expect("it leads to a field").name)?;
        let name = match ty {
            Ty::One(Type::Num) => "sort_by_number",
            Ty::One(Type::Str) => "sort_by_text",
            Ty::Enum(_) => "sort_by_place",
            _ => {
                let message = format!(
                    "`{SORT}` needs a field that is a num, str or enum, but `{}` is a {}{}",
                    text_of(expr),
                    self.type_name(ty),
                    self.sort_hint(expr, ty)
                );
                return fail(expr.span, message);
            }
        };
        let function = self.version_with(GENERIC, name, &name.replace('_', " "), item, Some(ty));
        let places = [lists, keys].map(|parts| Place { parts, is_item: false, position: 0 }).to_vec();
        self.pauses = true;
        self.calls.insert(function.0);
        let caller = self.current.as_ref().map(|current| current.id);
        self.sites.push(Site { caller, function, places: places.clone(), span });
        Ok(Some(Call { function, args: Vec::new(), places, before: Vec::new(), passed: Vec::new(), span }))
    }

    /// How to sort something with items of this type, to go at the end of an error message.
    fn sort_hint(&self, list: &ast::Expr, item: Ty) -> String {
        let Some(index) = self.struct_index(item) else { return String::new() };
        let can_sort = |path: &str| {
            let name = |text: &str| ast::Name { text: text.into(), span: list.span };
            let names: Vec<ast::Name> = path.split('.').skip(1).map(name).collect();
            let ty = self.fields(item, &names).map(|(_, ty)| ty);
            matches!(ty, Ok(Ty::One(Type::Num | Type::Str) | Ty::Enum(_)))
        };
        let mut parts = self.structs[index].parts.iter().filter(|part| !part.is_list);
        let field = parts.find(|part| can_sort(&part.path));
        let Some((field, _)) = field.zip(list.path()) else { return String::new() };
        format!("; to sort by one of its fields, write `{SORT}({}{})`", text_of(list), field.path)
    }

    /// Whether this is a list, or a field of all items of one, as in `enemies.hp`.
    fn leads_to_list(&self, expr: &ast::Expr) -> bool {
        self.looks_like_list(expr) || expr.path().is_some_and(|path| self.list_at(&path).is_some())
    }

    /// Resolves a call that is a statement of its own.
    fn whole_call(&mut self, call: &ast::Call) -> Result<Callee> {
        self.statement_call = Some(call.name.span.start);
        let callee = self.call(call);
        self.statement_call = None;
        callee
    }

    /// Resolves a call.
    fn call(&mut self, call: &ast::Call) -> Result<Callee> {
        let (before, mut callee) = self.capture(|checker| checker.checked_call(call))?;
        if let Callee::Function(call) = &mut callee {
            call.before = before;
        }
        Ok(callee)
    }

    /// The same, but leaves what fills its lists in `before`.
    fn checked_call(&mut self, call: &ast::Call) -> Result<Callee> {
        let name = &call.name;
        if name.text == HOOK_VOID || name.text == HOOK_RETURN {
            return Ok(Callee::Hook(self.hook(call)?));
        }
        if name.text == SORT
            && let [list] = &call.args[..]
            && let Some(sorted) = self.sort_by_field(list, name.span)?
        {
            return Ok(Callee::Function(sorted));
        }
        let mut args = Vec::new();
        let mut types = Vec::new();
        let mut places = Vec::new();
        let mut rows = Vec::new();
        let is_unknown = self.is_unknown_function(&name.text);
        // Whether `types` has all of them.
        let mut has_types = true;
        for (index, arg) in call.args.iter().enumerate() {
            if index == 0
                && SHOW_FUNCTIONS.contains(&name.text.as_str())
                && !self.is_replaced(&name.text)
                && self.looks_like_list(arg)
            {
                args.push(Operand::One(self.list_text(arg)?));
                types.push(Taken { ty: Ty::One(Type::Str), kind: TakenKind::Value });
                continue;
            }
            // The function is the mistake, and not that this is a list.
            if is_unknown && self.leads_to_list(arg) {
                match self.guess(arg) {
                    Some((ty, true)) => types.push(Taken { ty, kind: TakenKind::List }),
                    Some((ty, false)) => types.push(Taken { ty, kind: TakenKind::Value }),
                    None => has_types = false,
                }
                continue;
            }
            let is_named = |function: &&Function| function.name == name.text && self.can_see(function);
            let functions = self.functions.iter().filter(is_named);
            let taken = functions.filter_map(|function| function.types.get(index));
            let lists = taken.filter(|taken| taken.is_list() || self.is_list_type(taken.ty));
            let mut lists: Vec<(Ty, bool)> = lists.map(|taken| (taken.ty, taken.is_list())).collect();
            // For an empty list, the ones of the script count first.
            let is_own = |function: &&Function| !function.in_library && is_named(function);
            let own = self.functions.iter().filter(is_own).filter_map(|function| function.types.get(index));
            let own: Vec<(Ty, bool)> =
                own.map(|taken| (taken.ty, taken.is_list())).filter(|taken| lists.contains(taken)).collect();
            if !own.is_empty() {
                lists = own;
            }
            lists.dedup();
            let sorts_enum =
                index == 0 && name.text == SORT && matches!(self.guess(arg), Some((Ty::Enum(_), true)));
            let is_generic =
                sorts_enum || index == 0 && GENERIC_FUNCTIONS.iter().any(|(other, _)| *other == name.text);
            if index == 0
                && self.reads_fields(&name.text)
                && let Some((_, parts, ty)) = self.field_of_items(arg)?
            {
                if is_generic {
                    self.version(GENERIC, &name.text, &name.text, ty);
                }
                types.push(Taken { ty, kind: TakenKind::List });
                places.push(Place { parts, is_item: false, position: 0 });
                continue;
            }
            let takes_any = is_generic || self.takes_any_list(&name.text, index);
            if (takes_any || !lists.is_empty()) && self.looks_like_list(arg) {
                // A written-out list with other items is for the function for every type.
                let is_other = |only| takes_any && self.guess(arg).is_some_and(|seen| seen != only);
                let expected = if let [only] = lists[..] { Some(only) } else { None };
                let expected = expected.filter(|only| !is_other(*only));
                let mut held = self.held(arg, expected)?;
                let later = &call.args[index + 1..];
                if later.iter().any(|arg| arg.path().is_none() && self.looks_like_list(arg)) {
                    held = self.keep(held);
                }
                if held.is_list {
                    if is_generic {
                        let written = if sorts_enum { "sort_enum" } else { &name.text };
                        self.version(GENERIC, written, &name.text, held.ty);
                    }
                    if matches!(arg.kind, ast::ExprKind::Item { .. }) {
                        rows.push((types.len(), arg.span));
                    }
                    types.push(Taken { ty: held.ty, kind: TakenKind::List });
                    places.push(Place { parts: held.ids, is_item: false, position: args.len() });
                } else {
                    if name.text == IS_EMPTY && is_generic && self.is_list_type(held.ty) {
                        self.version(GENERIC, IS_EMPTY, IS_EMPTY, held.ty);
                    }
                    types.push(Taken { ty: held.ty, kind: TakenKind::Value });
                    args.push(Operand::Struct(StructValue::Variables(held.ids)));
                }
                continue;
            }
            let (arg, ty) = self.value(arg)?;
            args.push(arg);
            types.push(Taken { ty, kind: TakenKind::Value });
        }
        if SHOW_FUNCTIONS.contains(&name.text.as_str())
            && self.find_function(&name.text, &types).is_none()
            && let [taken, rest @ ..] = &types[..]
            && let Taken { ty: ty @ (Ty::Struct(_) | Ty::Enum(_) | Ty::One(Type::Bool)), .. } = taken
            && taken.kind == TakenKind::Value
        {
            let text = Taken { ty: Ty::One(Type::Str), kind: TakenKind::Value };
            let as_text: Vec<Taken> = std::iter::once(&text).chain(rest).copied().collect();
            if self.find_function(&name.text, &as_text).is_some() {
                let shown = match args.remove(0) {
                    Operand::Struct(value) => self.struct_text(value, *ty, call.args[0].span)?,
                    Operand::One(value) => value,
                };
                args.insert(0, Operand::One(shown));
                types = as_text;
            }
        }
        let found = match self.called_function(name, &types)? {
            Ok(found) => found,
            Err(fitting) => {
                let fitting: Vec<String> =
                    fitting.iter().map(|id| format!("`{}`", self.functions[id.0].signature)).collect();
                let message = format!(
                    "this could be {}; write all of the values, so that it is clear which one is meant",
                    fitting.join(" or ")
                );
                return fail(name.span, message);
            }
        };
        let Some(id) = found else {
            let called = if has_types { self.signature(&name.text, &types) } else { name.text.clone() };
            let mut message = format!("function `{called}` does not exist");
            let similar: Vec<String> = self
                .functions
                .iter()
                .filter(|function| function.name == name.text && self.can_see(function))
                .map(|function| format!("`{}`", function.signature))
                .chain(self.generic_signatures(&name.text))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if name.text == "join" && matches!(types[..], [Taken { kind: TakenKind::Value, .. }, _]) {
                message += "; use `+` to join text, as in `\"Hi \" + name`";
            } else if name.text == "length"
                && let [Taken { ty: ty @ Ty::Enum(_), .. }] = types[..]
            {
                message = format!(
                    "this is one value of the enum `{0}`, which has no length; `length({0})` is how many values there are, \
                     and `length(str(...))` how many letters this one has",
                    self.type_name(ty)
                );
            } else if name.text == CREATE_CLONE_OF && call.args.len() > 1 {
                message = format!(
                    "only `{CREATE_CLONE}(...)` can give values to a clone, in the script of the sprite itself; send \
                     the sprite a message with the values, and let it create the clone"
                );
            } else if !similar.is_empty() {
                message += &format!("; there is {}", similar.join(" and "));
                message += self.argument_hint(&name.text, &types);
                if name.text == SORT
                    && let [Taken { ty, kind: TakenKind::List }] = types[..]
                {
                    message += &self.sort_hint(&call.args[0], ty);
                }
                if self.is_generic(&name.text) && types.iter().any(|taken| self.is_list_type(taken.ty)) {
                    message += "; a type such as `T` cannot stand for a list, or for one that has lists in its items";
                }
            } else if self.is_hoisting && self.declares(&name.text, Kind::Function) {
                message = format!(
                    "`{}` only works while the project runs, and this has to be known before",
                    name.text
                );
            } else if self.declares(&name.text, Kind::Function) && !self.from_stage {
                message = format!("`{0}` is declared further down; move `fn {0}` above this line", name.text);
            } else if self.declares(&name.text, Kind::Struct) {
                message = declared_later(&name.text);
            } else if self.is_private_elsewhere(&name.text, &[Kind::Function, Kind::Struct, Kind::Enum]) {
                message = only_elsewhere(&name.text);
            } else if GENERIC_FUNCTIONS.iter().any(|(other, _)| *other == name.text)
                && types.first().is_some_and(|taken| self.is_list_type(taken.ty))
            {
                message = format!(
                    "`{}` cannot take a list with lists in it; go through it with `for (let item in {}) {{ }}`",
                    name.text,
                    text_of(&call.args[0])
                );
            } else if let Some((_, params)) =
                LIST_FUNCTIONS.iter().chain(&GENERIC_FUNCTIONS).find(|(other, _)| *other == name.text)
            {
                let params: String = params.iter().map(|param| format!(", {param}")).collect();
                message = format!("`{0}` needs a list first, as in `{0}(my_list{params})`", name.text);
                if name.text == "index_of"
                    && types.first().is_some_and(|taken| taken.ty == Ty::One(Type::Str))
                {
                    message += "; use `position_of` for a text";
                }
            } else if call.is_method {
                message += &format!("; `x.{0}(...)` is another way to write `{0}(x, ...)`", name.text);
            }
            return fail(name.span, message);
        };
        for (label, param) in call.labels.iter().zip(&self.functions[id.0].names) {
            if let Some(label) = label.as_ref().filter(|label| label.text != *param) {
                let message = format!(
                    "the values fit `{}`, but its parameter here is `{param}`, and not `{}`",
                    self.functions[id.0].signature, label.text
                );
                return fail(label.span, message);
            }
        }
        if self.functions[id.0].is_text_search()
            && let [Operand::One(text), Operand::One(part)] = &args[..]
            && (has_no_case(text) || has_no_case(part))
        {
            // One block gives the right answer.
            let slots = args.into_iter().zip(["STRING1", "STRING2"]).map(|(arg, key)| {
                let Operand::One(value) = arg else { unreachable!("both are texts") };
                Slot { key: key.into(), kind: SlotKind::Input(Type::Str), is_number: false, value }
            });
            return Ok(Callee::Hook(Hook { opcode: "operator_contains".into(), slots: slots.collect() }));
        }
        if self.functions[id.0].in_library && name.text == RANDOM {
            args.iter_mut().zip(&call.args).for_each(|(arg, written)| keep_point(arg, written));
        }
        let (mut args, places) = self.with_refs(id, args, places, call)?;
        let left_out = self.functions[id.0].defaults.iter().skip(call.args.len());
        args.extend(left_out.cloned().map(|default| default.expect("only these can be left out")));
        for (position, span) in rows {
            let before = self.functions[id.0].types[..position].iter();
            let place = before.filter(|taken| taken.kind != TakenKind::Value).count();
            self.copied_rows.push((id, place, span));
        }
        self.calls.insert(id.0);
        let caller = self.current.as_ref().map(|current| current.id);
        self.sites.push(Site { caller, function: id, places: places.clone(), span: name.span });
        if self.functions[id.0].from_stage && !self.from_stage {
            self.functions[id.0].first_call.get_or_insert(name.span);
        }
        if let FunctionBody::Binding(hook) = &mut self.functions[id.0].body {
            for slot in &mut hook.slots {
                if let Expr::Param(index) = &slot.value
                    && let Operand::One(arg) = &mut args[*index]
                {
                    let span = call.args.get(*index).map_or(name.span, |arg| arg.span);
                    if let (SlotKind::Field(_), Some(known)) = (&slot.kind, known(arg)) {
                        *arg = known;
                    }
                    check_slot(arg, &slot.kind, span)?;
                    note_name(&mut self.sent, &mut self.names, &slot.kind, arg, span);
                }
            }
        }
        Ok(Callee::Function(Call {
            function: id,
            args,
            places,
            before: Vec::new(),
            passed: Vec::new(),
            span: name.span,
        }))
    }

    /// Turns the values for `ref` parameters into places.
    fn with_refs(
        &mut self,
        id: FunctionId,
        args: Vec<Operand>,
        mut lists: Vec<Place>,
        call: &ast::Call,
    ) -> Result<(Vec<Operand>, Vec<Place>)> {
        let types = self.functions[id.0].types.clone();
        if types.iter().all(|taken| taken.kind != TakenKind::Ref) {
            return Ok((args, lists));
        }
        let (mut values, mut places) = (Vec::new(), Vec::new());
        let mut args = args.into_iter();
        lists.reverse();
        for (taken, written) in types.iter().zip(&call.args) {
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
            let mut arg = arg;
            if let Operand::Struct(value) = &mut arg {
                self.item_to_change(value, call.name.span, (id, places.len(), written.span));
            }
            let (parts, index) = match arg {
                Operand::One(Expr::Variable(id)) => {
                    let mut visible = self.visible.iter().map(|index| &self.bindings[*index]);
                    if let Some(counter) = visible.find(|other| other.is_counter && other.parts[..] == [id]) {
                        return fail(written.span, counter.counts());
                    }
                    (vec![id], None)
                }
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
        let fits = |f: &&Function| f.name == name && f.types.len() == args.len() && self.can_see(f);
        let mut candidates = self.functions.iter().filter(fits);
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
        let is_hat = call.name.text == HOOK_HAT;
        let block = if is_hat { blocks::find_hat(&opcode) } else { blocks::find(&opcode) };
        if block.is_none() && !blocks::is_unchecked(&opcode) {
            return fail(opcode_span, format!("\"{opcode}\" is not a Scratch block that can be used here"));
        }
        self.pauses |= blocks::pauses(&opcode);
        if blocks::needs_refresh(&opcode) {
            self.need_refresh(&opcode, &opcode, opcode_span)?;
        }
        if let Some(block) = &block {
            if !is_hat && block.returns_value != (call.name.text == HOOK_RETURN) {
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
            let (mut checked, ty) = self.expr(value)?;
            let mut kind = choices.unwrap_or(SlotKind::Input(ty));
            if let (SlotKind::Field(_), Some(known)) = (&kind, known(&checked)) {
                checked = known;
            }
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

    /// Makes a variable visible until the end of the current block. Returns the Scratch variables that hold it.
    fn declare(&mut self, name: &str, ty: Ty, is_list: bool, scope: Scope) -> Vec<VarId> {
        // Lists of constants in a function belong to the whole script too.
        let is_top_level = scope == Scope::TopLevel && self.scope() == Scope::TopLevel;
        let shown = if is_top_level { self.name_in_scratch(name) } else { name.into() };
        self.declare_as(name, &shown, ty, is_list, scope)
    }

    /// The same for a variable that is called `shown` in Scratch.
    fn declare_as(&mut self, name: &str, shown: &str, ty: Ty, is_list: bool, scope: Scope) -> Vec<VarId> {
        let parts = self.parts(shown, ty, is_list);
        let parts: Vec<VarId> = parts
            .into_iter()
            .map(|part| self.scratch_variable(&part.path, part.ty, part.is_list, scope))
            .collect();
        self.visible.push(self.bindings.len());
        self.bindings.push(Binding {
            name: name.into(),
            shown: shown.into(),
            home: self.home_in(scope),
            ty,
            is_list,
            scope,
            parts: parts.clone(),
            constant: None,
            is_constant: false,
            is_counter: false,
        });
        parts
    }

    /// The home of a variable that is declared here.
    fn home_in(&self, scope: Scope) -> Option<Home> {
        let is_outside = matches!(scope, Scope::Stage | Scope::TopLevel) && self.scope() == Scope::TopLevel;
        is_outside.then_some(self.home)
    }

    /// What sprites need to know about the last variable if it is one of the stage.
    fn shared_variable(&self) -> SharedVariable {
        let binding = self.bindings.last().expect("it was just declared");
        SharedVariable {
            name: binding.name.clone(),
            shown: binding.shown.clone(),
            ty: binding.ty,
            is_list: binding.is_list,
            kept: binding.parts.first().and_then(|id| self.variables[id.0].kept),
            is_constant: binding.is_constant,
            values: binding.parts.iter().filter_map(|id| self.constants.get(id).cloned()).collect(),
            home: self.home,
        }
    }

    /// The same for a constant, which needs no Scratch variable.
    fn declare_constant(&mut self, name: &str, ty: Ty, value: Operand, scope: Scope) {
        self.visible.push(self.bindings.len());
        self.bindings.push(Binding {
            name: name.into(),
            shown: name.into(),
            home: self.home_in(scope),
            ty,
            is_list: false,
            scope,
            parts: Vec::new(),
            constant: Some(value),
            is_constant: true,
            is_counter: false,
        });
    }

    /// The same for one with a list in it, which is in Scratch lists that nothing changes. These are there before
    /// anything runs, so they belong to the whole script, even if only one block knows the constant.
    fn declare_constant_lists(
        &mut self,
        name: &ast::Name,
        ty: Ty,
        is_list: bool,
        (before, stored): (&[Stmt], Parts),
        span: Span,
    ) -> Result<()> {
        let ids = self.declare(&name.text, ty, is_list, Scope::TopLevel);
        self.mark_constant();
        let initial: Vec<(VarId, Initial)> = match self.known_parts(before, stored) {
            Ok(initial) => ids.into_iter().zip(initial).collect(),
            Err(unknown) => {
                let later = "everything in a constant list has to be known before anything runs, such as 5 or \
                             `2 * SPEED`; use a variable instead";
                return fail(span, unknown.message(later));
            }
        };
        self.constants.extend(initial.iter().cloned());
        self.initial.extend(initial);
        Ok(())
    }

    /// Turns the last variable into a constant.
    fn mark_constant(&mut self) {
        let binding = self.bindings.last_mut().expect("it was just declared");
        binding.is_constant = true;
        binding.parts.iter().for_each(|id| self.variables[id.0].is_constant = true);
    }

    /// Fails if this is a constant, which nothing can change.
    fn check_can_change(&self, name: &ast::Name) -> Result<()> {
        if self.find_param(&name.text).is_none()
            && let Some(binding) = self.find_variable(&name.text).filter(|binding| binding.is_counter)
        {
            return fail(name.span, binding.counts());
        }
        let is_constant = self.find_param(&name.text).is_none()
            && self.find_variable(&name.text).is_some_and(|binding| binding.is_constant);
        if is_constant {
            let message =
                format!("`{0}` is a constant, so it cannot change; declare it with `let {0}`", name.text);
            return fail(name.span, message);
        }
        if let Some(index) = self.enum_named(&name.text) {
            let message = format!(
                "`{0}` is an enum, so its values cannot change; for a list to change, write `{1}[] list = {0};`",
                name.text, self.enums[index].name
            );
            return fail(name.span, message);
        }
        Ok(())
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
            self.variables.push(Variable {
                name: name.into(),
                ty,
                is_list,
                scope,
                kept: None,
                is_constant: false,
                is_enum: false,
            });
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
        if let Some(index) = self.enum_type(name) {
            return format!(
                "`{name}` is an enum; use one of its values, as in `{}`, or go through all of them with \
                 `for (let value in {name}) {{ }}`",
                self.enum_example(index)
            );
        }
        if self.type_names.iter().any(|(other, _)| other == name) {
            return format!("`{name}` is a type, and only an enum is also a list of its values");
        }
        if self.declares(name, Kind::Struct) {
            return declared_later(name);
        }
        if self.is_hoisting && self.declares(name, Kind::Constant) {
            return format!("constant `{name}` is declared further down; move it above this line");
        }
        if self.is_hoisting && self.declares(name, Kind::Variable) {
            return format!("`{name}` is a variable, and this has to be known before anything runs");
        }
        let is_private =
            self.is_private_elsewhere(name, &[Kind::Variable, Kind::Constant, Kind::Struct, Kind::Enum]);
        let here = self.scope();
        let in_event = |scope| matches!(scope, Scope::Event(_));
        let is_ended = |binding: &&Binding| binding.name == name && binding.home.is_none();
        if self.bindings.iter().filter(is_ended).any(|binding| binding.scope == here) {
            format!(
                "variable `{name}` only exists inside the `{{ }}` that declares it; to use it here, declare it before the `{{`"
            )
        } else if self.declares(name, Kind::Variable) || self.declares(name, Kind::Constant) {
            format!("variable `{name}` is declared further down; move it above this line")
        } else if is_private {
            only_elsewhere(name)
        } else if self.bindings.iter().any(|binding| binding.name == name && in_event(binding.scope)) {
            format!(
                "variable `{name}` only exists inside the `on` block that declares it; to share it, declare it above every `on` block"
            )
        } else if self.sprite_named(name).is_some() {
            format!(
                "`{name}` is a sprite; to read one of its variables, write its name behind it, as in `{name}.hp`"
            )
        } else {
            format!("variable `{name}` does not exist")
        }
    }

    /// Prefers the last one, because a function of the script hides one of the library.
    /// Whether what is being checked can call this function. What is made for a call in this script, such as a version of
    /// a function for every type, can come from the library or the stage, and those do not know the functions here.
    fn can_see(&self, function: &Function) -> bool {
        !function.is_version
            && function.home.is_for(self.file())
            && (function.in_library || !self.in_library && (function.from_stage || !self.from_stage))
    }

    fn find_function(&self, name: &str, args: &[Taken]) -> Option<FunctionId> {
        let fits = |function: &Function| {
            function.name == name
                && self.can_see(function)
                && function.types.len() == args.len()
                && function.types.iter().zip(args).all(|(taken, arg)| taken.fits(*arg))
        };
        let fitting = self.functions.iter().enumerate().filter(|(_, function)| fits(function));
        let best = fitting.max_by_key(|(id, function)| (function.home.is_private, *id));
        best.map(|(id, _)| FunctionId(id))
    }

    /// The function for a call with these arguments, which can leave out the ones that have a default. If several
    /// functions fit equally well, returns those.
    fn fitting_function(
        &self,
        name: &str,
        args: &[Taken],
    ) -> std::result::Result<Option<FunctionId>, Vec<FunctionId>> {
        let fits = |function: &Function| {
            function.name == name
                && self.can_see(function)
                && function.types.len() >= args.len()
                && function.types.iter().zip(args).all(|(taken, arg)| taken.fits(*arg))
                && function.defaults[args.len()..].iter().all(Option::is_some)
        };
        // Functions of the script hide the others, and one that takes exactly this is better.
        let rank = |function: &Function| {
            let is_exact = function.types.len() == args.len();
            (function.home.is_private, !function.in_library, !function.from_stage, is_exact)
        };
        let fitting = self.functions.iter().enumerate().filter(|(_, function)| fits(function));
        let fitting: Vec<_> = fitting.map(|(id, function)| (rank(function), FunctionId(id))).collect();
        let Some(best) = fitting.iter().map(|(rank, _)| *rank).max() else { return Ok(None) };
        let best: Vec<FunctionId> =
            fitting.into_iter().filter(|(rank, _)| *rank == best).map(|(_, id)| id).collect();
        if let [only] = best[..] { Ok(Some(only)) } else { Err(best) }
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
    if let StructValue::After(statements, value) = value {
        return after(statements, part(*value, range, ty));
    }
    if let StructValue::New(fields, _) = &value
        && fields.iter().all(is_written_out)
    {
        let mut start = 0;
        for field in fields {
            let end = start + single_values(field.clone()).len();
            if range.start < end {
                return match field {
                    // It is a field of this one.
                    Operand::Struct(value) if !matches!(ty, Ty::Struct(_)) || range.len() < end - start => {
                        part(value.clone(), range.start - start..range.end - start, ty)
                    }
                    field => field.clone(),
                };
            }
            start = end;
        }
    }
    let value = match value {
        StructValue::Variables(variables) => StructValue::Variables(variables[range].to_vec()),
        StructValue::Params(all) => StructValue::Params(all.start + range.start..all.start + range.end),
        StructValue::Item(lists, index) => StructValue::Item(lists[range].to_vec(), index),
        StructValue::Part(value, all) => {
            StructValue::Part(value, all.start + range.start..all.start + range.end)
        }
        value => StructValue::Part(Box::new(value), range),
    };
    if matches!(ty, Ty::Struct(_)) {
        return Operand::Struct(value);
    }
    Operand::One(match value {
        StructValue::Variables(variables) => Expr::Variable(variables[0]),
        StructValue::Params(range) => Expr::Param(range.start),
        StructValue::Item(lists, index) => Expr::Item(lists[0], index),
        StructValue::Part(value, range) => Expr::Part(value, range.start),
        _ => unreachable!("these were wrapped above"),
    })
}

/// A value that needs these statements to run first.
fn after(statements: Vec<Stmt>, value: Operand) -> Operand {
    if statements.is_empty() {
        return value;
    }
    match value {
        Operand::One(value) => Operand::One(Expr::After(statements, Box::new(value))),
        Operand::Struct(value) => Operand::Struct(StructValue::After(statements, Box::new(value))),
    }
}

/// The value of a parameter that takes up these in Scratch.
fn param_value(ty: Ty, range: Range<usize>) -> Operand {
    match ty {
        Ty::Struct(_) => Operand::Struct(StructValue::Params(range)),
        _ => Operand::One(Expr::Param(range.start)),
    }
}

/// The value of a variable that these hold.
fn variables(ids: &[VarId], ty: Ty) -> Operand {
    match ty {
        Ty::Struct(_) => Operand::Struct(StructValue::Variables(ids.to_vec())),
        _ => Operand::One(Expr::Variable(ids[0])),
    }
}

/// An item of the list that these hold.
fn item_of(lists: &[VarId], index: Box<Expr>, ty: Ty) -> Operand {
    match ty {
        Ty::Struct(_) => Operand::Struct(StructValue::Item(lists.to_vec(), index)),
        _ => Operand::One(Expr::Item(lists[0], index)),
    }
}

/// The letter of a text at a place, which starts at 1.
fn letter(place: Expr, text: Expr) -> Expr {
    text_block("operator_letter_of", vec![("LETTER", Type::Num, place), ("STRING", Type::Str, text)])
}

/// A Scratch block that gives a value, and what goes into it.
fn text_block(opcode: &str, inputs: Vec<(&str, Type, Expr)>) -> Expr {
    let slots = inputs.into_iter().map(|(key, ty, value)| Slot {
        key: key.into(),
        kind: SlotKind::Input(ty),
        is_number: ty == Type::Num,
        value,
    });
    Expr::Hook(Hook { opcode: opcode.into(), slots: slots.collect() })
}

/// A list of lists that these hold.
fn split_grid(item: Ty, ids: &[VarId]) -> Grid {
    let (ends, items) = ids.split_last().expect("it has at least two");
    Grid { item, items: items.to_vec(), ends: *ends }
}

/// How to write something in a message. Leaves out whatever is in brackets.
fn text_of(expr: &ast::Expr) -> String {
    match &expr.kind {
        ast::ExprKind::Variable(name) => name.clone(),
        ast::ExprKind::Field { object, field } => format!("{}.{}", text_of(object), field.text),
        ast::ExprKind::Item { list, .. } => format!("{}[...]", text_of(list)),
        ast::ExprKind::Call(call) => format!("{}(...)", call.name.text),
        ast::ExprKind::List(_) => "[...]".into(),
        _ => "this".into(),
    }
}

/// Whether working this out can call a function.
fn has_call(expr: &ast::Expr) -> bool {
    match &expr.kind {
        ast::ExprKind::Number { .. }
        | ast::ExprKind::Text(_)
        | ast::ExprKind::Bool(_)
        | ast::ExprKind::Variable(_)
        | ast::ExprKind::Nothing => false,
        ast::ExprKind::Field { object, .. } => has_call(object),
        ast::ExprKind::Item { list, index } => has_call(list) || has_call(index),
        ast::ExprKind::List(items) => items.iter().any(has_call),
        ast::ExprKind::Call(_) => true,
        ast::ExprKind::Negate(value) | ast::ExprKind::Not(value) => has_call(value),
        ast::ExprKind::Binary { left, right, .. } => has_call(left) || has_call(right),
        ast::ExprKind::Default(value, _) => has_call(value),
        ast::ExprKind::Choose { condition, yes, no } => [condition, yes, no].into_iter().any(|e| has_call(e)),
        ast::ExprKind::Switch { value, cases, otherwise } => {
            let inside = cases.iter().flat_map(|case| case.values.iter().chain([&case.value]));
            has_call(value) || inside.chain(otherwise.as_deref()).any(has_call)
        }
    }
}

/// What a value is if it does not depend on anything that runs.
fn evaluate(value: &Operand) -> Option<Operand> {
    Some(match value {
        Operand::One(value) => Operand::One(known(value)?),
        Operand::Struct(StructValue::New(fields, order)) => {
            let fields = fields.iter().map(evaluate).collect::<Option<_>>()?;
            Operand::Struct(StructValue::New(fields, order.clone()))
        }
        Operand::Struct(_) => return None,
    })
}

/// The same for a single value.
fn known(value: &Expr) -> Option<Expr> {
    use BinaryOp::{
        Add, And, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Modulo, Multiply, NotEqual, Or,
        Subtract,
    };
    Some(match value {
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) => value.clone(),
        Expr::Negate(value) => match known(value)? {
            Expr::Number(number) => Expr::Number(0.0 - number),
            _ => return None,
        },
        Expr::Not(value) => match known(value)? {
            Expr::Bool(value) => Expr::Bool(!value),
            _ => return None,
        },
        Expr::Join(left, right) => Expr::Text(known_text(left)? + &known_text(right)?),
        Expr::SameText(left, right) => Expr::Bool(known_text(left)? == known_text(right)?),
        Expr::Binary(op, left, right) => match (known(left)?, known(right)?) {
            (Expr::Number(left), Expr::Number(right)) => {
                let operator = match op {
                    Add => Operator::Add,
                    Subtract => Operator::Subtract,
                    Multiply => Operator::Multiply,
                    Divide => Operator::Divide,
                    Modulo => Operator::Modulo,
                    Equal => return Some(Expr::Bool(left == right)),
                    NotEqual => return Some(Expr::Bool(left != right)),
                    Less => return Some(Expr::Bool(left < right)),
                    LessEqual => return Some(Expr::Bool(left <= right)),
                    Greater => return Some(Expr::Bool(left > right)),
                    GreaterEqual => return Some(Expr::Bool(left >= right)),
                    And | Or => return None,
                };
                Expr::Number(fold::known(operator, left, right)?)
            }
            (Expr::Bool(left), Expr::Bool(right)) => Expr::Bool(match op {
                And => left && right,
                Or => left || right,
                Equal => left == right,
                NotEqual => left != right,
                _ => return None,
            }),
            // Two values of an enum.
            (Expr::Text(left), Expr::Text(right)) => Expr::Bool(match op {
                Equal => left == right,
                NotEqual => left != right,
                _ => return None,
            }),
            _ => return None,
        },
        _ => return None,
    })
}

/// A known value as Scratch would write it into a text.
fn known_text(value: &Expr) -> Option<String> {
    match known(value)? {
        Expr::Text(text) => Some(text),
        Expr::Bool(value) => Some(value.to_string()),
        // JavaScript writes all others with an exponent.
        Expr::Number(number) if number == 0.0 || (1e-6..1e21).contains(&number.abs()) => {
            Some(number_text(number))
        }
        _ => None,
    }
}

/// Whether two known values are the same, part by part.
fn are_same(left: &[Expr], right: &[Expr]) -> bool {
    left.iter().zip(right).all(|sides| match sides {
        (Expr::Number(left), Expr::Number(right)) => left == right,
        (Expr::Text(left), Expr::Text(right)) => left == right,
        (Expr::Bool(left), Expr::Bool(right)) => left == right,
        _ => false,
    })
}

fn only_for_sprites(subject: &str) -> String {
    format!("{subject} only works in the script of a sprite, not of the stage")
}

fn would_freeze(subject: &str) -> String {
    format!(
        "{subject} cannot be used in a [no_refresh] function, because the whole project would freeze while it waits"
    )
}

/// The error for a field of a list, instead of one of its items.
fn item_first(list: &str, fields: &[ast::Name]) -> String {
    let fields = ast::fields_text(fields);
    format!("`{list}` is a list, so the number of the item comes first, as in `{list}[0]{fields}`")
}

impl Source {
    /// Whether it is written out, or a calculation with values that are.
    fn is_known(&self) -> bool {
        match self {
            Source::Value(value) => evaluate(value).is_some(),
            Source::Items(items) => items.iter().all(|item| evaluate(item).is_some()),
            Source::List(_) => false,
        }
    }
}

impl Operand {
    /// For something that is not a struct.
    fn one(self) -> Expr {
        match self {
            Operand::One(value) => value,
            Operand::Struct(value) => unreachable!("a single value: {value:?}"),
        }
    }
}

/// Sets these variables and lists. The ranges are positions among them.
fn store_in(ids: &[VarId], stored: Vec<(Range<usize>, Source)>) -> Stmt {
    let stored = stored.into_iter().map(|(range, value)| Stored { ids: ids[range].to_vec(), value });
    Stmt::Store(stored.collect())
}

/// The error for a list of another sprite.
fn only_single_values(list: &str) -> String {
    format!(
        "`{list}` is a list, and Scratch can only read single values of another sprite; declare it in the stage's \
         script, where every sprite can use it"
    )
}

/// The error for a list where only a value works.
fn not_a_value(list: &str) -> String {
    format!("`{list}` is a list, which cannot be used as a value; use one of its items, as in `{list}[0]`")
}

/// Scratch looks at how the limits of a random number are written, and a number would lose the `.0` of `1.0`.
fn keep_point(arg: &mut Operand, written: &ast::Expr) {
    if let ast::ExprKind::Number { value, has_point: true } = written.kind
        && value.fract() == 0.0
    {
        *arg = Operand::One(Expr::Text(format!("{value:?}")));
    }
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
        sent.push(MessageUse {
            name: written_parts(value),
            values: Vec::new(),
            span,
            function: None,
            from_stage: false,
        });
    }
    let Expr::Text(name) = value else { return };
    if let SlotKind::Menu(menu, _) = slot
        && let Some((kind, others)) = NameKind::of_menu(menu)
        && !others.contains(&name.as_str())
    {
        let is_cloned = menu == "control_create_clone_of_menu";
        names.push(NameUse { kind, name: name.clone(), span, function: None, from_stage: false, is_cloned });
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

/// What the extension calls these keys, which have to be pressed one after the other.
fn makey_code(keys: &str, span: Span) -> Result<String> {
    let is_key = |key: &str| {
        ["left", "right", "up", "down", "space"].contains(&key.to_lowercase().as_str())
            || key.len() == 1 && key.bytes().all(|byte| byte.is_ascii_alphanumeric())
    };
    let keys: Vec<&str> = keys.split(' ').collect();
    if keys.len() < 2 || !keys.iter().all(|key| is_key(key)) {
        let message = "expected two or more keys with a space between them, as in \"left up right\"; these can be left, \
                       right, up, down, space, letters and digits";
        return fail(span, message);
    }
    Ok(keys.join(" ").to_uppercase())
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
    if (1..=choices.len()).all(|number| choices.contains(&number.to_string())) {
        return fail(
            span,
            format!("{text} is not valid here; expected a whole number from 1 to {}", choices.len()),
        );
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

/// Whether the end of these statements is never reached without a `return`. The body of most loops may be skipped, and so
/// may one half of an `if`, so an `if` only counts if both halves return.
fn always_returns(statements: &[Stmt]) -> bool {
    let is_true = |condition: &Expr| matches!(known(condition), Some(Expr::Bool(true)));
    statements.iter().any(|statement| match statement {
        Stmt::Return(_) => true,
        Stmt::If(_, body, otherwise) => always_returns(body) && always_returns(otherwise),
        // Only a `return` leaves an endless loop without a `break`.
        Stmt::While(condition, body) => is_true(condition) && !can_leave(body, false),
        Stmt::For { condition, body, .. } if is_true(condition) => !can_leave(body, false),
        // A `do` loop, whose first round always runs.
        Stmt::For { start, condition: Expr::Variable(again), step, body, is_own: true } => {
            let sets_true = |statement: &Stmt| {
                matches!(statement, Stmt::Set(ids, Operand::One(value), _) if ids[..] == [*again] && is_true(value))
            };
            sets_true(start)
                && (sets_true(step) && !can_leave(body, false)
                    || always_returns(body) && !can_leave(body, true))
        }
        _ => false,
    })
}

/// Whether a `break` in the body of a loop can leave that loop. With `or_round`, a `continue` counts too.
fn can_leave(body: &[Stmt], or_round: bool) -> bool {
    body.iter().any(|statement| match statement {
        Stmt::Break => true,
        Stmt::Continue => or_round,
        Stmt::If(_, body, otherwise) => can_leave(body, or_round) || can_leave(otherwise, or_round),
        // The ones in another loop are about that one.
        _ => false,
    })
}

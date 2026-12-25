//! Writes a lowered program as the JSON blocks of a Scratch 3 target.

use std::collections::BTreeSet;

use serde_json::{Map, Value as Json, json};

use crate::blocks::NAME_MENUS;
use crate::fold;
use crate::lower::{
    Block, HookBlock, HookInput, Operator, Procedure, Program, Value, VarRef, hook_size, size, stops_script,
};
use crate::sema::{Event, Hat, HatInput, STARTED_MESSAGE, Type};
use crate::syntax::ast::number_text;

/// Codes for the values Scratch writes directly into an input.
const NUMBER: u8 = 4;
const COUNT: u8 = 6;
const INTEGER: u8 = 7;
const COLOR: u8 = 9;
const TEXT: u8 = 10;
const MESSAGE: u8 = 11;
const VARIABLE: u8 = 12;

/// What Scratch calls the first message of a project.
pub const DEFAULT_MESSAGE: &str = "message1";

/// Produces block identifiers that are unique across the whole project.
#[derive(Debug, Default)]
pub struct BlockIds(usize);

impl BlockIds {
    fn next(&mut self) -> String {
        self.0 += 1;
        // Scripts are written in the order of their identifiers, and Scratch starts them in that order.
        format!("id_{:07}", self.0 - 1)
    }
}

/// What makes the `on started` blocks run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    GreenFlag,
    /// A message from the stage, once every target has reset its variables.
    Message,
}

impl Start {
    /// Scratch does not promise an order for the scripts of the green flag. That matters if there are variables to
    /// reset that more than one of them could use. `programs` are all the targets of the project.
    pub fn choose(programs: &[&Program]) -> Start {
        let started = |program: &Program| {
            program.scripts.iter().filter(|s| s.event == Event::Started && !s.body.is_empty()).count()
        };
        let everywhere: usize = programs.iter().map(|program| started(program)).sum();
        let is_ordered = programs.iter().all(|program| {
            // The reset can be part of the target's own `on started`, but only of one.
            let users = if program.is_stage { everywhere } else { started(program) };
            program.reset.is_empty() || users == 0 || (users == 1 && started(program) == 1)
        });
        if is_ordered { Start::GreenFlag } else { Start::Message }
    }
}

/// The identifier of a message. Scratch does not tell upper and lower case apart.
pub fn message_id(name: &str) -> String {
    format!("message:{}", name.to_lowercase())
}

/// The names that blocks of a target can pick from.
#[derive(Debug, Default)]
pub struct AssetNames {
    pub costumes: Vec<String>,
    pub backdrops: Vec<String>,
    pub sounds: Vec<String>,
    pub messages: Vec<String>,
}

impl AssetNames {
    /// What to put into a menu instead of `value`, if Scratch could confuse the number of something with its name.
    fn distinguish(&self, menu: &str, value: &Value, is_number: bool) -> Option<Value> {
        let names = match menu {
            "looks_costume" => &self.costumes,
            "looks_backdrops" => &self.backdrops,
            "sound_sounds_menu" => &self.sounds,
            _ => return None,
        };
        let operator = |op, left, right| Some(Value::Operator(op, Box::new(left), Box::new(right)));
        if is_number {
            // The menu would show the one with this name, and a copy of the block would pick it.
            return match value {
                Value::Computed(number) if names.contains(&number_text(*number)) => {
                    operator(Operator::Add, Value::Number(0.0), Value::Number(*number))
                }
                _ => None,
            };
        }
        // `str(...)` leaves a number as it is, and then Scratch does not look at the names.
        let is_like_a_name = |name: &String| name.parse::<f64>().is_ok() || name == "true" || name == "false";
        if !names.iter().any(is_like_a_name) {
            return None;
        }
        match value {
            Value::Computed(number) => Some(Value::Text(number_text(*number))),
            Value::Text(_) | Value::Number(_) | Value::Operator(Operator::Join, ..) => None,
            Value::Hook(hook) if matches!(hook.opcode.as_str(), "operator_letter_of" | "sensing_answer") => {
                None
            }
            _ => operator(Operator::Join, Value::Text(String::new()), value.clone()),
        }
    }
}

pub fn generate(
    program: &Program,
    start: Start,
    names: &AssetNames,
    ids: &mut BlockIds,
) -> Map<String, Json> {
    let warp = program.procedures.iter().filter(|procedure| procedure.warp);
    let mut generator = Generator {
        ids,
        names,
        blocks: Map::new(),
        warp: warp.map(|procedure| procedure.proccode.as_str()).collect(),
        y: 0,
    };
    let mut reset = program.reset.clone();
    if start == Start::Message && program.is_stage {
        let name = HookInput::Message(Value::Text(STARTED_MESSAGE.into()));
        let inputs = vec![("BROADCAST_INPUT".into(), name)];
        reset.push(Block::Hook(HookBlock { opcode: "event_broadcast".into(), inputs }));
    }
    let resets = program
        .scripts
        .iter()
        .position(|s| start == Start::GreenFlag && s.event == Event::Started && !s.body.is_empty());
    if resets.is_none() && !reset.is_empty() {
        generator.event(Contents::new("event_whenflagclicked"), &reset);
    }
    for (index, script) in program.scripts.iter().enumerate() {
        if let Event::Hat(hat) = &script.event {
            generator.hat(hat, &script.body);
            continue;
        }
        let hat = hat(&script.event, start, program.is_stage);
        if resets == Some(index) {
            let body: Vec<Block> = reset.iter().chain(&script.body).cloned().collect();
            generator.event(hat, &body);
        } else {
            generator.event(hat, &script.body);
        }
    }
    for procedure in &program.procedures {
        generator.procedure(procedure);
    }
    generator.blocks
}

struct Generator<'a> {
    ids: &'a mut BlockIds,
    names: &'a AssetNames,
    blocks: Map<String, Json>,
    /// The custom blocks that run all at once.
    warp: BTreeSet<&'a str>,
    /// Where the next script goes in the editor.
    y: usize,
}

/// The parts of a block that differ between opcodes.
struct Contents {
    opcode: String,
    inputs: Map<String, Json>,
    fields: Map<String, Json>,
    mutation: Option<Json>,
}

impl Contents {
    fn new(opcode: &str) -> Self {
        Contents { opcode: opcode.into(), inputs: Map::new(), fields: Map::new(), mutation: None }
    }

    fn input(mut self, key: &str, value: Json) -> Self {
        self.inputs.insert(key.into(), value);
        self
    }

    fn field(mut self, key: &str, value: Json) -> Self {
        self.fields.insert(key.into(), value);
        self
    }

    fn mutation(mut self, mut mutation: Json) -> Self {
        mutation["tagName"] = json!("mutation");
        mutation["children"] = json!([]);
        self.mutation = Some(mutation);
        self
    }
}

impl Generator<'_> {
    fn insert(&mut self, id: String, parent: &str, next: Option<&str>, shadow: bool, contents: Contents) {
        let mut block = json!({
            "opcode": contents.opcode,
            "inputs": contents.inputs,
            "fields": contents.fields,
            "next": next,
            "parent": parent,
            "shadow": shadow,
            "topLevel": false,
        });
        if let Some(mutation) = contents.mutation {
            block["mutation"] = mutation;
        }
        self.blocks.insert(id, block);
    }

    fn event(&mut self, hat: Contents, body: &[Block]) {
        let id = self.ids.next();
        self.event_with(id, hat, body);
    }

    fn event_with(&mut self, id: String, hat: Contents, body: &[Block]) {
        let next = self.stack(body, &id);
        self.script(id, &hat.opcode, json!(hat.inputs), json!(hat.fields), next, body);
    }

    /// The same for the event of an extension, which can have menus that are blocks of their own.
    fn hat(&mut self, hat: &Hat, body: &[Block]) {
        let id = self.ids.next();
        let mut contents = Contents::new(&hat.opcode);
        for (key, input) in &hat.inputs {
            contents = match input {
                HatInput::Number(number) => contents.input(key, json!([1, [NUMBER, number_text(*number)]])),
                HatInput::Text(text) => contents.input(key, json!([1, [TEXT, text]])),
                HatInput::Field(choice) => contents.field(key, json!([choice, null])),
                HatInput::Menu(opcode, choice) => {
                    let menu = self.ids.next();
                    let field = Contents::new(opcode).field(menu_field(opcode, key), json!([choice, null]));
                    self.insert(menu.clone(), &id, None, true, field);
                    contents.input(key, json!([1, menu]))
                }
            };
        }
        self.event_with(id, contents, body);
    }

    /// A block that starts a script.
    fn script(
        &mut self,
        id: String,
        opcode: &str,
        inputs: Json,
        fields: Json,
        next: Option<String>,
        body: &[Block],
    ) {
        let block = json!({
            "opcode": opcode,
            "inputs": inputs,
            "fields": fields,
            "next": next,
            "parent": null,
            "shadow": false,
            "topLevel": true,
            "x": 0,
            "y": self.y,
        });
        self.blocks.insert(id, block);
        self.y += 200 + height(body);
    }

    fn procedure(&mut self, procedure: &Procedure) {
        let definition = self.ids.next();
        let prototype = self.ids.next();
        let argument_ids = argument_ids(procedure.params.len());
        let mut contents = Contents::new("procedures_prototype").mutation(json!({
            "proccode": procedure.proccode,
            "argumentids": json!(argument_ids).to_string(),
            "argumentnames": json!(procedure.params).to_string(),
            "argumentdefaults": json!(vec![""; procedure.params.len()]).to_string(),
            "warp": procedure.warp.to_string(),
        }));
        for (key, name) in argument_ids.iter().zip(&procedure.params) {
            let reporter = self.ids.next();
            self.insert(reporter.clone(), &prototype, None, true, param_reporter(name));
            contents = contents.input(key, json!([1, reporter]));
        }
        self.insert(prototype.clone(), &definition, None, true, contents);
        let first = self.stack(&procedure.body, &definition);
        self.script(
            definition,
            "procedures_definition",
            json!({ "custom_block": [1, prototype] }),
            json!({}),
            first,
            &procedure.body,
        );
    }

    /// Writes blocks that run one after the other. Returns the first one's identifier.
    fn stack(&mut self, blocks: &[Block], parent: &str) -> Option<String> {
        let ids: Vec<String> = blocks.iter().map(|_| self.ids.next()).collect();
        for (index, block) in blocks.iter().enumerate() {
            let contents = self.block(block, &ids[index]);
            let previous = if index == 0 { parent } else { &ids[index - 1] };
            let next = ids.get(index + 1).map(String::as_str);
            self.insert(ids[index].clone(), previous, next, false, contents);
        }
        ids.into_iter().next()
    }

    fn block(&mut self, block: &Block, id: &str) -> Contents {
        match block {
            Block::Change(variable, value) => Contents::new("data_changevariableby")
                .input("VALUE", self.input(value, id, Type::Num))
                .field("VARIABLE", reference(variable)),
            Block::Set(variable, value) => Contents::new("data_setvariableto")
                .input("VALUE", self.input(value, id, Type::Num))
                .field("VARIABLE", reference(variable)),
            Block::Call { proccode, args, .. } => {
                let argument_ids = argument_ids(args.len());
                let mut contents = Contents::new("procedures_call").mutation(json!({
                    "proccode": proccode,
                    "argumentids": json!(argument_ids).to_string(),
                    "warp": self.warp.contains(proccode.as_str()).to_string(),
                }));
                for (key, arg) in argument_ids.iter().zip(args) {
                    contents = contents.input(key, self.input(arg, id, Type::Str));
                }
                contents
            }
            Block::Hook(hook) => self.hook(hook, id),
            Block::If(condition, body, otherwise) if otherwise.is_empty() => {
                self.branch("control_if", condition, body, id)
            }
            Block::If(condition, body, otherwise) => {
                let contents = self.branch("control_if_else", condition, body, id);
                match self.stack(otherwise, id) {
                    Some(first) => contents.input("SUBSTACK2", json!([2, first])),
                    None => contents,
                }
            }
            Block::RepeatUntil(condition, body) if fold::known_bool(condition) == Some(false) => {
                match self.stack(body, id) {
                    Some(first) => Contents::new("control_forever").input("SUBSTACK", json!([2, first])),
                    None => Contents::new("control_forever"),
                }
            }
            Block::RepeatUntil(condition, body) => self.branch("control_repeat_until", condition, body, id),
            Block::Repeat(rounds, body) => {
                let mut rounds = self.input(rounds, id, Type::Num);
                if rounds.as_array().is_some_and(|input| input.len() == 3) {
                    rounds[2] = json!([COUNT, "10"]);
                } else {
                    rounds[1][0] = json!(COUNT);
                }
                let contents = Contents::new("control_repeat").input("TIMES", rounds);
                match self.stack(body, id) {
                    Some(first) => contents.input("SUBSTACK", json!([2, first])),
                    None => contents,
                }
            }
            Block::Jump(_) => unreachable!("loops replace their jumps"),
            Block::Stop => Contents::new("control_stop")
                .field("STOP_OPTION", json!(["this script", null]))
                .mutation(json!({ "hasnext": "false" })),
            Block::Append(list, value) => Contents::new("data_addtolist")
                .input("ITEM", self.input(value, id, Type::Str))
                .field("LIST", reference(list)),
            Block::Insert(list, position, value) => Contents::new("data_insertatlist")
                .input("INDEX", self.position(position, id))
                .input("ITEM", self.input(value, id, Type::Str))
                .field("LIST", reference(list)),
            Block::Replace(list, position, value) => Contents::new("data_replaceitemoflist")
                .input("INDEX", self.position(position, id))
                .input("ITEM", self.input(value, id, Type::Str))
                .field("LIST", reference(list)),
            Block::Remove(list, position) => Contents::new("data_deleteoflist")
                .input("INDEX", self.position(position, id))
                .field("LIST", reference(list)),
            Block::Restore(list, variable) => {
                let item = self.reporter(id, |_, _| {
                    Contents::new("data_itemoflist")
                        .input("INDEX", json!([1, [INTEGER, "last"]]))
                        .field("LIST", reference(list))
                });
                Contents::new("data_setvariableto")
                    .input("VALUE", json!([3, item, [NUMBER, "0"]]))
                    .field("VARIABLE", reference(variable))
            }
            Block::RemoveLast(list) => Contents::new("data_deleteoflist")
                .input("INDEX", json!([1, [INTEGER, "last"]]))
                .field("LIST", reference(list)),
            Block::Clear(list) => Contents::new("data_deletealloflist").field("LIST", reference(list)),
            Block::Show(variable, is_shown) => {
                let (opcode, key) = match (variable.is_list, is_shown) {
                    (false, true) => ("data_showvariable", "VARIABLE"),
                    (false, false) => ("data_hidevariable", "VARIABLE"),
                    (true, true) => ("data_showlist", "LIST"),
                    (true, false) => ("data_hidelist", "LIST"),
                };
                Contents::new(opcode).field(key, reference(variable))
            }
        }
    }

    fn branch(&mut self, opcode: &str, condition: &Value, body: &[Block], id: &str) -> Contents {
        let contents = Contents::new(opcode).input("CONDITION", self.input(condition, id, Type::Bool));
        match self.stack(body, id) {
            Some(first) => contents.input("SUBSTACK", json!([2, first])),
            None => contents,
        }
    }

    fn hook(&mut self, hook: &HookBlock, id: &str) -> Contents {
        let mut contents = Contents::new(&hook.opcode);
        if hook.opcode == "control_stop" {
            contents = contents.mutation(json!({ "hasnext": (!stops_script(hook)).to_string() }));
        }
        for (key, input) in &hook.inputs {
            contents = match input {
                // A limit such as `1.0`, which a number would not keep.
                HookInput::Value(Type::Num, Value::Text(limit)) if hook.opcode == "operator_random" => {
                    contents.input(key, json!([1, [NUMBER, limit]]))
                }
                HookInput::Value(ty, value) => contents.input(key, self.input(value, id, *ty)),
                HookInput::Field(choice) => contents.field(key, json!([literal_text(choice), null])),
                HookInput::Message(name @ (Value::Text(_) | Value::Number(_) | Value::Computed(_))) => {
                    let name = literal_text(name);
                    contents.input(key, json!([1, [MESSAGE, name, message_id(&name)]]))
                }
                HookInput::Message(name) => {
                    let mut input = self.input(name, id, Type::Str);
                    // The menu under the value has to show a message that exists.
                    let message = self.names.messages.first().map_or(DEFAULT_MESSAGE, String::as_str);
                    input[2] = json!([MESSAGE, message, message_id(message)]);
                    contents.input(key, input)
                }
                HookInput::Color(Value::Text(color)) => contents.input(key, json!([1, [COLOR, color]])),
                HookInput::Color(value) => {
                    let mut input = self.input(value, id, Type::Str);
                    input[2] = json!([COLOR, "#000000"]);
                    contents.input(key, input)
                }
                HookInput::Menu { opcode, shown, value, is_number } => {
                    let clear = self.names.distinguish(opcode, value, *is_number);
                    let value = clear.as_ref().unwrap_or(value);
                    let menu = self.ids.next();
                    let is_literal = matches!(value, Value::Text(_) | Value::Number(_) | Value::Computed(_));
                    let choice = match value {
                        // A number means something else than a text only for the menus with names.
                        Value::Computed(number) if NAME_MENUS.contains(&opcode.as_str()) => {
                            json_number(*number)
                        }
                        _ if is_literal => literal_text(value).into(),
                        _ => shown.clone().into(),
                    };
                    let field = Contents::new(opcode).field(menu_field(opcode, key), json!([choice, null]));
                    self.insert(menu.clone(), id, None, true, field);
                    if is_literal {
                        contents.input(key, json!([1, menu]))
                    } else {
                        // The menu stays under the value, and shows when that is taken out.
                        let mut input = self.input(value, id, Type::Str);
                        input[2] = json!(menu);
                        contents.input(key, input)
                    }
                }
            };
        }
        contents
    }

    /// Writes a value into an input of the block `parent`. `ty` decides what the slot shows when emptied.
    fn input(&mut self, value: &Value, parent: &str, ty: Type) -> Json {
        if ty == Type::Bool && matches!(value, Value::Variable(_) | Value::Param(_) | Value::Item(..)) {
            // Only blocks with pointed ends fit into these slots, and variables, arguments and items have round ones.
            let text = Value::Text("true".into());
            let is_true = Value::Operator(Operator::Equal, Box::new(value.clone()), Box::new(text));
            return self.input(&is_true, parent, ty);
        }
        let reporter = match value {
            Value::Number(number) => return json!([1, [NUMBER, number_text(*number)]]),
            Value::Computed(number) => return json!([1, [NUMBER, json_number(*number)]]),
            Value::Text(text) => return json!([1, [TEXT, text]]),
            Value::Variable(variable) => json!([VARIABLE, variable.name, variable.id]),
            Value::Param(name) => self.reporter(parent, |_, _| param_reporter(name)),
            Value::Hook(hook) => self.reporter(parent, |generator, id| generator.hook(hook, id)),
            Value::Item(list, position) => self.reporter(parent, |generator, id| {
                Contents::new("data_itemoflist")
                    .input("INDEX", generator.position(position, id))
                    .field("LIST", reference(list))
            }),
            Value::Length(list) => self
                .reporter(parent, |_, _| Contents::new("data_lengthoflist").field("LIST", reference(list))),
            Value::Contains(list, item) => self.reporter(parent, |generator, id| {
                Contents::new("data_listcontainsitem")
                    .input("ITEM", generator.input(item, id, Type::Str))
                    .field("LIST", reference(list))
            }),
            Value::Position(list, item) => self.reporter(parent, |generator, id| {
                Contents::new("data_itemnumoflist")
                    .input("ITEM", generator.input(item, id, Type::Str))
                    .field("LIST", reference(list))
            }),
            Value::Not(operand) => self.reporter(parent, |generator, id| {
                Contents::new("operator_not").input("OPERAND", generator.input(operand, id, Type::Bool))
            }),
            Value::Operator(op, left, right) => self.reporter(parent, |generator, id| {
                let (opcode, key, operands) = operator(*op);
                Contents::new(opcode)
                    .input(&format!("{key}1"), generator.input(left, id, operands))
                    .input(&format!("{key}2"), generator.input(right, id, operands))
            }),
        };
        match ty {
            Type::Bool => json!([2, reporter]),
            Type::Num => json!([3, reporter, [NUMBER, "0"]]),
            Type::Str => json!([3, reporter, [TEXT, ""]]),
        }
    }

    /// Like `input`, for the position of an item in a list.
    fn position(&mut self, value: &Value, parent: &str) -> Json {
        let mut input = self.input(value, parent, Type::Num);
        match value {
            Value::Number(_) | Value::Computed(_) => input[1][0] = json!(INTEGER),
            _ => input[2] = json!([INTEGER, "1"]),
        }
        input
    }

    fn reporter(&mut self, parent: &str, contents: impl FnOnce(&mut Self, &str) -> Contents) -> Json {
        let id = self.ids.next();
        let contents = contents(self, &id);
        self.insert(id.clone(), parent, None, false, contents);
        json!(id)
    }
}

/// Roughly how tall blocks are in the editor, so that scripts do not cover each other.
fn height(blocks: &[Block]) -> usize {
    let heights = blocks.iter().map(|block| {
        let (nesting, body) = match block {
            Block::Set(_, value) | Block::Change(_, value) => (size(value).0, 0),
            Block::Call { args, .. } => (args.iter().map(|arg| size(arg).0).max().unwrap_or(0), 0),
            Block::Hook(hook) => (hook_size(hook).0, 0),
            Block::If(condition, body, otherwise) => (
                size(condition).0,
                60 + height(body) + if otherwise.is_empty() { 0 } else { 40 + height(otherwise) },
            ),
            Block::RepeatUntil(condition, body) => (size(condition).0, 60 + height(body)),
            Block::Repeat(rounds, body) => (size(rounds).0, 60 + height(body)),
            Block::Restore(..) => (1, 0),
            Block::Append(_, value) | Block::Remove(_, value) => (size(value).0, 0),
            Block::Insert(_, position, value) | Block::Replace(_, position, value) => {
                (size(position).0.max(size(value).0), 0)
            }
            Block::Stop | Block::Jump(_) | Block::RemoveLast(_) | Block::Clear(_) | Block::Show(..) => (0, 0),
        };
        50 + 8 * nesting + body
    });
    heights.sum()
}

/// The name of the field in a menu that is a block of its own, for the input `key`.
fn menu_field<'a>(opcode: &'a str, key: &'a str) -> &'a str {
    // In extensions, the menu has a name of its own, as in `pen_menu_colorParam`.
    opcode.split_once("_menu_").map_or(key, |(_, name)| name)
}

/// The block that starts the script of an event, and its fields.
fn hat(event: &Event, start: Start, is_stage: bool) -> Contents {
    let message = |name: &str| {
        let field = json!([name, message_id(name)]);
        Contents::new("event_whenbroadcastreceived").field("BROADCAST_OPTION", field)
    };
    let above = |what: &str, number: f64| {
        Contents::new("event_whengreaterthan")
            .input("VALUE", json!([1, [NUMBER, number_text(number)]]))
            .field("WHENGREATERTHANMENU", json!([what, null]))
    };
    match event {
        Event::Started if start == Start::Message => message(STARTED_MESSAGE),
        Event::Started => Contents::new("event_whenflagclicked"),
        Event::Clicked if is_stage => Contents::new("event_whenstageclicked"),
        Event::Clicked => Contents::new("event_whenthisspriteclicked"),
        Event::Cloned => Contents::new("control_start_as_clone"),
        Event::KeyPressed(key) => {
            Contents::new("event_whenkeypressed").field("KEY_OPTION", json!([key, null]))
        }
        Event::Received(name) => message(name),
        Event::Backdrop(name) => {
            Contents::new("event_whenbackdropswitchesto").field("BACKDROP", json!([name, null]))
        }
        Event::TimerAbove(seconds) => above("TIMER", *seconds),
        Event::LoudnessAbove(loudness) => above("LOUDNESS", *loudness),
        Event::Hat(_) => unreachable!("these have blocks for their menus"),
    }
}

fn argument_ids(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("arg_{index}")).collect()
}

fn reference(variable: &VarRef) -> Json {
    json!([variable.name, variable.id])
}

fn param_reporter(name: &str) -> Contents {
    Contents::new("argument_reporter_string_number").field("VALUE", json!([name, null]))
}

/// The text of a menu option, which semantic analysis has checked to be a literal.
fn literal_text(value: &Value) -> String {
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) | Value::Computed(number) => number_text(*number),
        other => unreachable!("menu option is not a literal: {other:?}"),
    }
}

/// A number instead of a text. Scratch treats the two differently in some blocks.
fn json_number(number: f64) -> Json {
    const LARGEST: f64 = 9_007_199_254_740_991.0;
    if number.fract() == 0.0 && number.abs() <= LARGEST { json!(number as i64) } else { json!(number) }
}

/// The opcode, the prefix of its two inputs, and what they hold.
fn operator(op: Operator) -> (&'static str, &'static str, Type) {
    match op {
        Operator::Add => ("operator_add", "NUM", Type::Num),
        Operator::Subtract => ("operator_subtract", "NUM", Type::Num),
        Operator::Multiply => ("operator_multiply", "NUM", Type::Num),
        Operator::Divide => ("operator_divide", "NUM", Type::Num),
        Operator::Modulo => ("operator_mod", "NUM", Type::Num),
        Operator::And => ("operator_and", "OPERAND", Type::Bool),
        Operator::Or => ("operator_or", "OPERAND", Type::Bool),
        Operator::Equal => ("operator_equals", "OPERAND", Type::Str),
        Operator::Greater => ("operator_gt", "OPERAND", Type::Str),
        Operator::Less => ("operator_lt", "OPERAND", Type::Str),
        Operator::Join => ("operator_join", "STRING", Type::Str),
    }
}

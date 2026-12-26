//! What a project prints, and how it finds mistakes while it runs.
//!
//! Scratch has nowhere to print to, so this is a list on the stage. The newest line comes first, because a list on the
//! stage does not scroll down by itself.

use super::{
    Block, Display, HookBlock, HookInput, Lowerer, Params, Procedure, Uses, Value, VarRef, shared_path,
};
use crate::diagnostics::Span;
use crate::fold::{self, literal_bool, not, operator};
use crate::imports::Files;
use crate::lower::Operator;
use crate::sema::{Call, DisplayStyle, Expr, FunctionBody, Piece, StructValue, Type, VarId};
use crate::syntax::ast::BinaryOp;

/// How to look for mistakes that only show up while the project runs.
#[derive(Debug, Clone, Copy)]
pub struct Debugging<'a> {
    /// The ones that the script is in.
    pub files: &'a Files,
    /// The ones of the stage, if this is a sprite's script. It can use functions from there.
    pub stage_files: Option<&'a Files>,
    /// Whether to look for mistakes that Scratch ignores, and not only for what `assert` finds.
    pub has_checks: bool,
}

/// The list of the stage with everything that the project has printed.
pub fn output() -> VarRef {
    // The space keeps this apart from the names in scripts.
    VarRef { name: "debug output".into(), id: ".:debug output".into(), ty: Type::Str, is_list: true }
}

/// Covers the lower part of the stage, so that long lines fit.
pub fn output_display() -> Display {
    Display { place: Some((-240.0, -20.0)), size: Some((480.0, 160.0)), style: DisplayStyle::Normal }
}

pub(super) fn print(line: Value) -> [Block; 2] {
    [Block::Insert(output(), Value::Number(1.0), line), Block::Show(output(), true)]
}

/// A custom block that looks for a mistake. All of them can run at the same time in several scripts, because they have no
/// variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Check {
    /// Reports a mistake, and stops the project.
    Report,
    /// Whether an item exists.
    Item,
    /// Whether a new item can go somewhere.
    Insert,
    /// Whether a row of a list of lists exists.
    Row,
    /// Whether a list has any items.
    Filled,
    Divisor,
}

impl Check {
    /// The label and parameters of its custom block.
    fn header(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Check::Report => ("report %s at %s", &["problem", "line"]),
            Check::Item => {
                ("check item %s of %s with length %s at %s", &["number", "list", "length", "line"])
            }
            Check::Insert => {
                ("check inserting at %s in %s with length %s at %s", &["number", "list", "length", "line"])
            }
            Check::Row => ("check row %s of %s with length %s at %s", &["number", "list", "length", "line"]),
            Check::Filled => (
                "check for %s that %s with length %s has items at %s",
                &["function", "list", "length", "line"],
            ),
            Check::Divisor => ("check dividing by %s at %s", &["number", "line"]),
        }
    }

    fn body(self) -> Vec<Block> {
        let param = |name: &str| Value::Param(name.into());
        let text = |text: &str| Value::Text(text.into());
        let join = |parts: Vec<Value>| {
            parts.into_iter().reduce(|left, right| operator(Operator::Join, left, right)).expect("not empty")
        };
        let zero = || Value::Number(0.0);
        // Scratch rounds down, so 1.5 is item 1. Something that is not a number is never less than one.
        let is_outside = |end: Value| {
            let is_before = operator(Operator::Less, param("number"), zero());
            operator(Operator::Or, is_before, not(operator(Operator::Less, param("number"), end)))
        };
        let missing = |what: &str| {
            let length = [text("; its length is "), param("length")];
            join(
                [text(what), param("number"), text(" in "), param("list")]
                    .into_iter()
                    .chain(length)
                    .collect(),
            )
        };
        let (is_wrong, problem) = match self {
            Check::Report => {
                let [insert, show] = print(join(vec![param("line"), text(": "), param("problem")]));
                let stop = HookBlock {
                    opcode: "control_stop".into(),
                    inputs: vec![("STOP_OPTION".into(), HookInput::Field(text("all")))],
                };
                // In a function without screen refresh, Scratch goes on for a moment after it has stopped everything.
                return vec![
                    insert,
                    show,
                    Block::If(literal_bool(true), vec![Block::Hook(stop)], Vec::new()),
                    Block::RepeatUntil(literal_bool(false), Vec::new()),
                ];
            }
            Check::Item => (is_outside(param("length")), missing("there is no item ")),
            Check::Row => (is_outside(param("length")), missing("there is no row ")),
            Check::Insert => {
                let end = operator(Operator::Add, param("length"), Value::Number(1.0));
                (is_outside(end), missing("nothing can be inserted at "))
            }
            Check::Filled => (
                operator(Operator::Equal, param("length"), zero()),
                join(vec![param("function"), text(" needs an item, but "), param("list"), text(" is empty")]),
            ),
            Check::Divisor => (operator(Operator::Equal, param("number"), zero()), text("this divides by 0")),
        };
        let report = Check::Report.call(vec![problem, param("line")]);
        vec![Block::If(is_wrong, vec![report], Vec::new())]
    }

    fn call(self, args: Vec<Value>) -> Block {
        Block::Call { proccode: self.header().0.into(), args, uses: Uses::default() }
    }

    fn procedure(self) -> Procedure {
        let (proccode, params) = self.header();
        // With screen refresh, so that reporting a mistake does not freeze the project.
        Procedure {
            proccode: proccode.into(),
            params: params.iter().map(|name| (*name).into()).collect(),
            body: self.body(),
            warp: false,
        }
    }
}

impl Lowerer<'_> {
    /// Whether to look for mistakes in the current code. The library knows what it does.
    fn has_checks(&self) -> bool {
        self.debugging.has_checks && self.function.is_none_or(|id| !self.script.functions[id.0].in_library)
    }

    /// The files that the current code is in.
    fn files(&self) -> &Files {
        let is_from_stage = self.function.is_some_and(|id| self.script.functions[id.0].from_stage);
        self.debugging.stage_files.filter(|_| is_from_stage).unwrap_or(self.debugging.files)
    }

    /// The path and line of the current statement.
    fn line(&self) -> Value {
        Value::Text(self.place.map_or(String::new(), |place| self.files().line(place)))
    }

    /// Runs one of the custom blocks. The line comes last in `args`.
    fn check(&mut self, check: Check, args: Vec<Value>) -> Block {
        for needed in [Check::Report, check] {
            self.checks.entry(needed).or_insert_with(|| needed.procedure());
        }
        check.call(args)
    }

    /// Reports the mistake in the statement at this place, and stops the project.
    pub(super) fn fail(&mut self, text: Option<Value>, place: Span) -> Block {
        let text = text.unwrap_or_else(|| {
            Value::Text(format!("{} failed", self.files().text(place).trim_end_matches(';').trim_end()))
        });
        let line = Value::Text(self.files().line(place));
        self.check(Check::Report, vec![text, line])
    }

    /// Whether working out a value looks for a mistake, without the values inside it.
    pub(super) fn has_check(&self, value: Piece) -> bool {
        let can_fail = match value {
            Piece::One(Expr::Item(_, index)) | Piece::Struct(StructValue::Item(_, index)) => {
                !matches!(**index, Expr::Cell(..))
            }
            Piece::One(Expr::Cell(..) | Expr::RowLength(..)) => true,
            Piece::One(Expr::Binary(BinaryOp::Divide | BinaryOp::Modulo, _, right)) => {
                !matches!(**right, Expr::Number(_))
            }
            _ => false,
        };
        can_fail && self.has_checks()
    }

    /// Keeps a value in a variable, and holds back the check of it until something needs the value.
    fn checked(&mut self, value: Value, check: Check, others: impl FnOnce(&Value) -> Vec<Value>) -> Value {
        let kept = Value::Variable(self.temporary());
        let Value::Variable(temporary) = &kept else { unreachable!("it was just created") };
        let mut args = vec![kept.clone()];
        args.append(&mut others(&kept));
        args.push(self.line());
        let blocks = vec![Block::Set(temporary.clone(), value), self.check(check, args)];
        self.delayed.push((temporary.clone(), blocks));
        kept
    }

    /// What a list is called in the script.
    fn list_name(&self, lists: &[VarId]) -> String {
        let names: Vec<&str> = lists.iter().map(|id| self.script.variables[id.0].name.as_str()).collect();
        let name = if let [name] = names[..] { name } else { shared_path(&names) };
        name.trim_end_matches(" row ends").to_owned()
    }

    /// The name and length of a list.
    fn described(&self, lists: &[VarId]) -> Vec<Value> {
        vec![Value::Text(self.list_name(lists)), Value::Length(self.variable(lists[0]))]
    }

    /// The number of an item in these lists, which belong together.
    pub(super) fn checked_index(
        &mut self,
        check: Check,
        index: &Expr,
        lists: &[VarId],
        params: &Params,
        out: &mut Vec<Block>,
    ) -> Value {
        let value = self.expr(index, params, out);
        // The row and the column have their own checks.
        if !self.has_checks() || matches!(index, Expr::Cell(..)) {
            return value;
        }
        let others = self.described(lists);
        self.checked(value, check, |_| others)
    }

    /// The number of a row of a list of lists. `ends` says where each of them ends.
    pub(super) fn checked_row(&mut self, ends: VarId, row: Value) -> Value {
        if !self.has_checks() {
            return row;
        }
        let others = self.described(&[ends]);
        self.checked(row, Check::Row, |_| others)
    }

    /// The numbers of a row and of an item in it.
    pub(super) fn checked_cell(&mut self, ends: VarId, row: Value, column: Value) -> (Value, Value) {
        if !self.has_checks() {
            return (row, column);
        }
        let row = self.checked_row(ends, row);
        let others = self.described_row(ends, &row);
        let column = self.checked(column, Check::Item, |_| others);
        (row, column)
    }

    /// The name and length of a row.
    fn described_row(&self, ends: VarId, row: &Value) -> Vec<Value> {
        let name = Value::Text(format!("{}[", self.list_name(&[ends])));
        let name = operator(Operator::Join, name, row.clone());
        let name = operator(Operator::Join, name, Value::Text("]".into()));
        let (start, end) = self.row(ends, row.clone());
        vec![name, operator(Operator::Subtract, end, start)]
    }

    /// What something is divided by.
    pub(super) fn checked_divisor(&mut self, divisor: Value) -> Value {
        // Whoever writes out `1 / 0` knows what it does.
        if !self.has_checks() || fold::number(&divisor).is_some() {
            return divisor;
        }
        self.checked(divisor, Check::Divisor, |_| Vec::new())
    }

    /// Looks for mistakes in what a function of the library is given, because these ignore them.
    pub(super) fn check_call(&mut self, call: &Call, args: &mut [Value], out: &mut Vec<Block>) {
        let script = self.script;
        let function = &script.functions[call.function.0];
        if !self.has_checks() || !function.in_library || matches!(function.body, FunctionBody::Binding(_)) {
            return;
        }
        let mut check = |lowerer: &mut Self, check: Check, value: &mut Value, others: Vec<Value>| {
            let kept = lowerer.temporary();
            let value = std::mem::replace(value, Value::Variable(kept.clone()));
            out.push(Block::Set(kept.clone(), value));
            let args = std::iter::once(Value::Variable(kept)).chain(others).chain([lowerer.line()]);
            let block = lowerer.check(check, args.collect());
            out.push(block);
        };
        match function.name.as_str() {
            name @ ("pop" | "random_item") => {
                let list = self.described(&call.places[0].parts);
                let args = std::iter::once(Value::Text(name.into())).chain(list).chain([self.line()]);
                let block = self.check(Check::Filled, args.collect());
                out.push(block);
            }
            // The functions in `rows.spc` that take the number of a row.
            name @ ("copy row" | "insert row" | "replace row" | "clear row" | "remove row" | "add to row"
            | "insert into row" | "remove from row") => {
                let ends = call.places[1].parts[0];
                let others = self.described(&[ends]);
                let kind = if name == "insert row" { Check::Insert } else { Check::Row };
                check(self, kind, &mut args[0], others);
                if matches!(name, "insert into row" | "remove from row") {
                    let others = self.described_row(ends, &args[0]);
                    let kind = if name == "insert into row" { Check::Insert } else { Check::Item };
                    check(self, kind, &mut args[1], others);
                }
            }
            _ => {}
        }
    }
}

//! Loops through lists, texts and numbers, and jumps to loops with a name.
//!
//! In `for (ref enemy in enemies) { enemy.hp -= 1; }`, the name stands for the item itself. The block is therefore checked
//! as if it said `enemies[enemy number].hp -= 1`, so that everything that works for an item works for the name too. The
//! list gets a name of its own for that, `enemy list`, because the block can have another variable with the name that the
//! script uses. Scripts cannot write names with a space themselves.

use super::{
    Binding, Checker, Crossed, Expr, Grid, ListAt, Loop, Operand, RowArg, Stmt, StructValue, Ty, Type, VarId,
    has_call, item_of, known, letter, split_grid, text_block, text_of,
};
use crate::diagnostics::{Result, Span, fail};
use crate::syntax::ast::{self, BinaryOp, StmtKind};

/// The items that a `for` loop with `ref` goes through.
struct Items {
    /// The name that the block has for the list, or for the list of lists that it is a row of.
    alias: String,
    /// Which row it is.
    row: Option<ast::Expr>,
    /// The type of an item, and whether each one is a list of these.
    item: (Ty, bool),
    length: Expr,
}

/// What a name in a block stands for: the item with this number.
struct Item<'a> {
    name: &'a str,
    list: &'a str,
    /// The row comes first, if it is in one.
    numbers: Vec<ast::Expr>,
}

impl Binding {
    /// The error for changing a variable that counts the rounds of a loop.
    pub(super) fn counts(&self) -> String {
        format!(
            "`{0}` counts the rounds of its loop, so it cannot change; copy it first, as in `let copy = {0};`, or use a \
             loop such as `for (let {0} = 0; {0} < 10; {0}++) {{ }}`",
            self.name
        )
    }
}

impl Checker<'_> {
    /// Checks any statement. A loop also gets what jumps from inside it to a loop around it need.
    pub(super) fn labeled_statement(&mut self, statement: &ast::Stmt, out: &mut Vec<Stmt>) -> Result<()> {
        let (label, statement) = match &statement.kind {
            StmtKind::Labeled { label, body } => (Some(label.text.clone()), &**body),
            _ => (None, statement),
        };
        let is_loop = matches!(
            statement.kind,
            StmtKind::While { .. }
                | StmtKind::DoWhile { .. }
                | StmtKind::For { .. }
                | StmtKind::ForEach(_)
                | StmtKind::Repeat { .. }
        );
        if !is_loop {
            return self.own_statement(statement, out);
        }
        self.loops.push(Loop { label, leaves: None, goes_on: None, crossed: Default::default() });
        let mut checked = Vec::new();
        self.own_statement(statement, &mut checked)?;
        let Loop { crossed, .. } = self.loops.pop().expect("it was just added");
        let no = Operand::One(Expr::Bool(false));
        // The loop right inside the one that is meant is the first that can see the jump.
        let around = self.loops.len();
        let is_first = |crossed: &&Crossed| crossed.target + 1 == around;
        out.extend(
            crossed.iter().filter(is_first).map(|crossed| Stmt::Set(vec![crossed.flag], no.clone(), None)),
        );
        out.append(&mut checked);
        for Crossed { target, is_break, flag } in crossed {
            let is_there = target + 1 == around;
            let jump = if is_there && !is_break { Stmt::Continue } else { Stmt::Break };
            out.push(Stmt::If(Expr::Variable(flag), vec![jump], Vec::new()));
        }
        Ok(())
    }

    /// `break` or `continue`. For a loop further out, this leaves the innermost one, and the ones in between check why.
    pub(super) fn jump(&mut self, label: Option<&ast::Name>, is_break: bool, out: &mut Vec<Stmt>) -> Stmt {
        let Some(label) = label else {
            return if is_break { Stmt::Break } else { Stmt::Continue };
        };
        let is_meant = |other: &Loop| other.label.as_ref() == Some(&label.text);
        let target = self.loops.iter().position(is_meant).expect("the parser found it");
        let Loop { leaves, goes_on, .. } = &self.loops[target];
        let flag = match if is_break { *leaves } else { *goes_on } {
            Some(flag) => flag,
            None => {
                let name = format!("{} {}", if is_break { "leave" } else { "continue" }, label.text);
                let flag = self.declare(&name, Ty::One(Type::Bool), false, self.scope())[0];
                let Loop { leaves, goes_on, .. } = &mut self.loops[target];
                *(if is_break { leaves } else { goes_on }) = Some(flag);
                flag
            }
        };
        for between in &mut self.loops[target + 1..] {
            between.crossed.insert(Crossed { target, is_break, flag });
        }
        out.push(Stmt::Set(vec![flag], Operand::One(Expr::Bool(true)), None));
        Stmt::Break
    }

    /// `for (let name in list) { body }`.
    pub(super) fn for_each(&mut self, each: &ast::ForEach, out: &mut Vec<Stmt>) -> Result<()> {
        let ast::ForEach { index, name, list, end, body, .. } = each;
        let list = &*self.moved(list);
        if let Some(index) = index.as_ref().filter(|index| index.text == name.text) {
            return fail(name.span, format!("variable `{}` already exists", index.text));
        }
        if let Some(end) = end {
            return self.for_each_number(each, list, &self.moved(end), out);
        }
        if !self.looks_like_list(list) {
            return match self.value(list)? {
                (_, ty) if each.is_ref => fail(list.span, self.no_list(&text_of(list), ty)),
                (Operand::One(text), Ty::One(Type::Str)) => self.for_each_letter(each, text, out),
                (_, found) => {
                    let hint = match found {
                        Ty::One(Type::Num) => "; to count, write `0..10`, which goes from 0 to 9",
                        _ => "",
                    };
                    let found = self.type_name(found);
                    fail(list.span, format!("expected a list or text to go through, found {found}{hint}"))
                }
            };
        }
        if each.is_ref {
            return self.for_each_ref(each, list, out);
        }
        let scope = self.new_name(name)?;
        let path = list.path();
        let known = path.as_ref().and_then(|path| self.whole_list(path));
        // `item` is the type of its items, which are lists if it is not a list of plain values.
        let (ids, ty_of_list, is_flat) = match known {
            Some(known) => known,
            None => {
                let hidden = ast::Name { text: format!("{} list", name.text), span: list.span };
                let nameless = ast::Name { text: String::new(), span: list.span };
                let Some((stored, ty, is_list)) = self.whole(&nameless, None, false, list)? else {
                    unreachable!("it looks like a list")
                };
                let declared = self.declare_whole(&hidden, ty, is_list, scope, stored);
                out.append(&mut self.before);
                out.extend(declared);
                let ids = self.bindings.last().expect("it was just declared").parts.clone();
                (ids, ty, is_list)
            }
        };
        let (item, are_lists) = self.item_type(ty_of_list, is_flat);
        self.check_item_type(each, (item, are_lists), "items")?;
        let number = self.item_number(each)?;
        let index = Box::new(Expr::Variable(number));
        let length = self.length(&ids, ty_of_list);
        let mut statements = Vec::new();
        if is_flat {
            let value = item_of(&ids, index.clone(), item);
            statements.push(Stmt::Set(self.declare(&name.text, item, false, scope), value, None));
        } else if are_lists {
            let grid = split_grid(item, &ids);
            let row = self.declare(&name.text, item, true, scope);
            let args = vec![RowArg::Value(Operand::One(*index)), RowArg::List(row)];
            statements.push(self.row_call("copy_row", &grid, args, list.span));
        } else {
            let to = self.declare(&name.text, item, false, scope);
            statements = self.read_item(ty_of_list, &ids, &index, &to, list.span);
        }
        statements.append(&mut self.block(body)?);
        out.push(count_up(number, Expr::Number(0.0), length, statements));
        Ok(())
    }

    /// The variables that hold the list at this path, its type, and whether it is a list of plain values. That is the type
    /// of these, or else the one of the whole list.
    fn whole_list(&mut self, path: &ast::Path) -> Option<(Vec<VarId>, Ty, bool)> {
        match self.list_at(path) {
            Some(ListAt { lists, ty, .. }) => Some((lists, ty, true)),
            None => match self.value(&path.expr()) {
                Ok((Operand::Struct(StructValue::Variables(ids)), ty)) => Some((ids, ty, false)),
                _ => None,
            },
        }
    }

    /// The type of the items of such a list, and whether each one is a list of these.
    fn item_type(&self, ty: Ty, is_flat: bool) -> (Ty, bool) {
        if is_flat {
            return (ty, false);
        }
        match self.table_item(ty) {
            Some(item) => (item, false),
            None => (self.grid_item(ty).expect("it is a list of lists"), true),
        }
    }

    /// How many items such a list has.
    fn length(&self, ids: &[VarId], ty: Ty) -> Expr {
        Expr::Length(match self.table_item(ty) {
            Some(_) => self.counted(ty, ids),
            None => *ids.last().expect("there is one"),
        })
    }

    /// Creates the variable that counts the items, which only has a name in the script if the loop has one for it.
    fn item_number(&mut self, each: &ast::ForEach) -> Result<VarId> {
        let hidden = format!("{} number", each.name.text);
        let name = match &each.index {
            Some(index) => {
                self.new_name(index)?;
                &index.text
            }
            None => &hidden,
        };
        Ok(self.declare_counter(name))
    }

    fn declare_counter(&mut self, name: &str) -> VarId {
        let id = self.declare(name, Ty::One(Type::Num), false, self.scope())[0];
        self.bindings.last_mut().expect("it was just declared").is_counter = true;
        id
    }

    /// Fails if the type in front of the name is not the one of the `items`.
    fn check_item_type(
        &mut self,
        each: &ast::ForEach,
        (item, are_lists): (Ty, bool),
        items: &str,
    ) -> Result<()> {
        let ast::ForEach { name, ty: Some(written), is_list, .. } = each else { return Ok(()) };
        let (ty, is_list) = self.written_type(written, *is_list, name.span)?;
        if (ty, is_list) == (item, are_lists) {
            return Ok(());
        }
        let (expected, found) = (self.returned_name(item, are_lists), self.returned_name(ty, is_list));
        let message =
            format!("the {items} are {expected}, and not {found}; write `{expected} {}`", name.text);
        fail(written.span().unwrap_or(name.span), message)
    }

    /// `for (let name in text) { body }`, which goes through the letters that the text has at the start.
    fn for_each_letter(&mut self, each: &ast::ForEach, text: Expr, out: &mut Vec<Stmt>) -> Result<()> {
        let ast::ForEach { index, name, body, .. } = each;
        let scope = self.new_name(name)?;
        let letters = Ty::One(Type::Str);
        self.check_item_type(each, (letters, false), "letters of a text")?;
        let text = self.kept_for_loop(text, letters, &format!("{} text", name.text), out);
        let number = self.item_number(each)?;
        // Scratch counts letters from 1, but the script from 0.
        let is_shown = index.is_some();
        let place = match is_shown {
            true => {
                Expr::Binary(BinaryOp::Add, Box::new(Expr::Variable(number)), Box::new(Expr::Number(1.0)))
            }
            false => Expr::Variable(number),
        };
        let value = Operand::One(letter(place, text.clone()));
        let mut statements = vec![Stmt::Set(self.declare(&name.text, letters, false, scope), value, None)];
        statements.append(&mut self.block(body)?);
        let length = text_block("operator_length", vec![("STRING", Type::Str, text)]);
        out.push(if is_shown {
            count_up(number, Expr::Number(0.0), length, statements)
        } else {
            count(number, Expr::Number(1.0), BinaryOp::LessEqual, length, statements)
        });
        Ok(())
    }

    /// `for (let name in first..end) { body }`. Both numbers are worked out once, before the first round.
    fn for_each_number(
        &mut self,
        each: &ast::ForEach,
        first: &ast::Expr,
        end: &ast::Expr,
        out: &mut Vec<Stmt>,
    ) -> Result<()> {
        let ast::ForEach { index, name, is_ref, body, .. } = each;
        if *is_ref {
            return fail(
                name.span,
                format!(
                    "these numbers are not in a list, so there is nothing to change; write `let {}`",
                    name.text
                ),
            );
        }
        if let Some(index) = index {
            let message = format!(
                "only the items of a list and the letters of a text have a number, so leave out `{}` here",
                index.text
            );
            return fail(index.span, message);
        }
        self.new_name(name)?;
        let number = Ty::One(Type::Num);
        self.check_item_type(each, (number, false), "numbers in a range")?;
        let (has_calls, last) = (has_call(first), end);
        let mut first = self.expect(first, Type::Num)?;
        let last = self.expect(last, Type::Num)?;
        if has_calls && known(&last).is_none() {
            // It is worked out before the other one.
            first = self.kept_for_loop(first, number, &format!("{} start", name.text), out);
        }
        let first = known(&first).unwrap_or(first);
        let last = self.kept_for_loop(last, number, &format!("{} end", name.text), out);
        let counter = self.declare_counter(&name.text);
        let statements = self.block(body)?;
        out.push(count_up(counter, first, last, statements));
        Ok(())
    }

    /// A value that stays the same for the whole loop, in a variable with this name if it has to be.
    fn kept_for_loop(&mut self, value: Expr, ty: Ty, name: &str, out: &mut Vec<Stmt>) -> Expr {
        match known(&value) {
            Some(known) => known,
            None if matches!(value, Expr::Param(_)) => value,
            None => {
                let kept = self.declare(name, ty, false, self.scope());
                out.append(&mut self.before);
                out.push(Stmt::Set(kept.clone(), Operand::One(value), None));
                Expr::Variable(kept[0])
            }
        }
    }

    /// `for (ref name in list) { body }`, where changes to the name change the item.
    fn for_each_ref(&mut self, each: &ast::ForEach, list: &ast::Expr, out: &mut Vec<Stmt>) -> Result<()> {
        let ast::ForEach { index, name, body, .. } = each;
        let scope = self.new_name(name)?;
        let Items { alias, row, item, length } = self.items_to_change(each, list, out)?;
        self.check_item_type(each, item, "items")?;
        let number = self.item_number(each)?;
        let number_name =
            index.as_ref().map_or_else(|| format!("{} number", name.text), |index| index.text.clone());
        // Nothing looks into it, but the block cannot have another variable with this name.
        self.declare_name(&name.text, Vec::new(), (Ty::One(Type::Num), false), scope);
        let mut body = body.clone();
        let numbers = row.into_iter().chain([variable(number_name, name.span)]).collect();
        Item { name: &name.text, list: &alias, numbers }.replace_in(&mut body)?;
        let statements = self.block(&body)?;
        out.push(count_up(number, Expr::Number(0.0), length, statements));
        Ok(())
    }

    /// Finds the list that such a loop goes through, which has to be one that can change.
    fn items_to_change(
        &mut self,
        each: &ast::ForEach,
        list: &ast::Expr,
        out: &mut Vec<Stmt>,
    ) -> Result<Items> {
        let name = &each.name.text;
        let row_of = match &list.kind {
            ast::ExprKind::Item { list, index } if self.looks_like_grid(list) => Some((&**list, &**index)),
            _ => None,
        };
        let Some(path) = row_of.map_or(list, |(grid, _)| grid).path() else {
            let message = format!(
                "`ref` changes the items of a list, and this one is not in a variable; put it in one first, or write \
                 `let {name}`"
            );
            return fail(list.span, message);
        };
        self.check_can_change(&path.name)?;
        let (ids, ty, is_flat) = self.whole_list(&path).expect("it looks like a list");
        let Some((grid, index)) = row_of else {
            let alias = format!("{name} list");
            let (item, length) = (self.item_type(ty, is_flat), self.length(&ids, ty));
            self.declare_name(&alias, ids, (ty, is_flat), self.scope());
            return Ok(Items { alias, row: None, item, length });
        };
        let Grid { item, ends, .. } = split_grid(self.grid_item(ty).expect("it has rows"), &ids);
        let checked = self.item_index(ends, &text_of(grid), index)?;
        let alias = format!("{name} rows");
        self.declare_name(&alias, ids, (ty, false), self.scope());
        // The block could change what the number is made of. It cannot do that for the ones of other loops.
        let is_fixed = match &index.kind {
            ast::ExprKind::Number { .. } => true,
            ast::ExprKind::Variable(name) => {
                self.find_variable(name).is_some_and(|binding| binding.is_counter)
            }
            _ => false,
        };
        let (row, checked) = if is_fixed {
            (index.clone(), checked)
        } else {
            let kept = format!("{name} row");
            let id = self.declare(&kept, Ty::One(Type::Num), false, self.scope())[0];
            out.append(&mut self.before);
            out.push(Stmt::Set(vec![id], Operand::One(checked), None));
            (variable(kept, index.span), Expr::Variable(id))
        };
        let length = Expr::RowLength(ends, Box::new(checked));
        Ok(Items { alias, row: Some(row), item: (item, false), length })
    }

    /// Makes something visible that is in these variables or lists already.
    fn declare_name(
        &mut self,
        name: &str,
        parts: Vec<VarId>,
        (ty, is_list): (Ty, bool),
        scope: super::Scope,
    ) {
        self.visible.push(self.bindings.len());
        self.bindings.push(Binding {
            name: name.into(),
            shown: name.into(),
            home: None,
            ty,
            is_list,
            scope,
            parts,
            constant: None,
            is_constant: false,
            is_counter: false,
        });
    }
}

/// A loop that counts up from `first`, up to the number before `end`.
fn count_up(counter: VarId, first: Expr, end: Expr, body: Vec<Stmt>) -> Stmt {
    count(counter, first, BinaryOp::Less, end, body)
}

fn count(counter: VarId, first: Expr, op: BinaryOp, last: Expr, body: Vec<Stmt>) -> Stmt {
    Stmt::For {
        start: Box::new(Stmt::Set(vec![counter], Operand::One(first), None)),
        condition: Expr::Binary(op, Box::new(Expr::Variable(counter)), Box::new(last)),
        step: Box::new(Stmt::Change(counter, Expr::Number(1.0), None)),
        body,
        is_own: true,
    }
}

fn variable(name: String, span: Span) -> ast::Expr {
    ast::Expr { kind: ast::ExprKind::Variable(name), span, depth: 0 }
}

/// Shows an item as the script does, with the name that its loop has for it.
pub(super) fn item_as_written(code: &str) -> String {
    code.replace(" rows[...][...]", "").replace(" list[...]", "")
}

impl Item<'_> {
    fn replace_in(&self, statements: &mut [ast::Stmt]) -> Result<()> {
        statements.iter_mut().try_for_each(|statement| self.statement(statement))
    }

    fn statement(&self, statement: &mut ast::Stmt) -> Result<()> {
        match &mut statement.kind {
            StmtKind::Declare { value, .. } | StmtKind::Constant { value, .. } => self.value(value),
            StmtKind::Assign { place, value, .. } => {
                self.place(place)?;
                self.value(value)
            }
            StmtKind::Call(call) => self.values(&mut call.args),
            StmtKind::Break(_) | StmtKind::Continue(_) => Ok(()),
            StmtKind::Labeled { body, .. } => self.statement(body),
            StmtKind::Return(value) => self.values(value),
            StmtKind::If { condition, body, otherwise } => {
                self.value(condition)?;
                self.replace_in(body)?;
                self.replace_in(otherwise)
            }
            StmtKind::While { condition: value, body }
            | StmtKind::DoWhile { condition: value, body }
            | StmtKind::Repeat { count: value, body, .. } => {
                self.value(value)?;
                self.replace_in(body)
            }
            StmtKind::For { start, condition, step, body } => {
                self.statement(start)?;
                self.value(condition)?;
                self.statement(step)?;
                self.replace_in(body)
            }
            StmtKind::ForEach(ast::ForEach { list, end, body, .. }) => {
                self.value(list)?;
                self.values(end)?;
                self.replace_in(body)
            }
            StmtKind::Switch { value, cases, otherwise } => {
                self.value(value)?;
                for case in cases {
                    self.values(&mut case.values)?;
                    self.replace_in(&mut case.body)?;
                }
                otherwise.iter_mut().try_for_each(|body| self.replace_in(body))
            }
        }
    }

    fn values<'e>(&self, values: impl IntoIterator<Item = &'e mut ast::Expr>) -> Result<()> {
        values.into_iter().try_for_each(|value| self.value(value))
    }

    fn value(&self, value: &mut ast::Expr) -> Result<()> {
        use ast::ExprKind;
        match &mut value.kind {
            ExprKind::Variable(name) if name == self.name => {
                let span = value.span;
                let list = variable(self.list.into(), span);
                *value = self.numbers.iter().fold(list, |list, number| ast::Expr {
                    depth: list.depth + 1,
                    kind: ExprKind::Item { list: Box::new(list), index: Box::new(number.clone()) },
                    span,
                });
                Ok(())
            }
            ExprKind::Number { .. }
            | ExprKind::Text(_)
            | ExprKind::Bool(_)
            | ExprKind::Variable(_)
            | ExprKind::Nothing => Ok(()),
            ExprKind::List(items) => self.values(items),
            ExprKind::Item { list: left, index: right } | ExprKind::Binary { left, right, .. } => {
                self.value(left)?;
                self.value(right)
            }
            ExprKind::Field { object: value, .. }
            | ExprKind::Negate(value)
            | ExprKind::Not(value)
            | ExprKind::Default(value, _) => self.value(value),
            ExprKind::Call(call) => self.values(&mut call.args),
            ExprKind::Choose { condition, yes, no } => self.values([&mut **condition, yes, no]),
            ExprKind::Switch { value, cases, otherwise } => {
                self.value(value)?;
                for case in cases {
                    self.values(&mut case.values)?;
                    self.value(&mut case.value)?;
                }
                self.values(otherwise.as_deref_mut())
            }
        }
    }

    fn place(&self, place: &mut ast::Place) -> Result<()> {
        self.values(&mut place.index)?;
        self.values(place.column.as_deref_mut())?;
        let ast::Place { path, index, column, between, fields } = place;
        if path.name.text != self.name {
            return Ok(());
        }
        let span = path.name.span;
        // The script can write one more number behind the item, if that has a list in it.
        let (own, inner) = match (&self.numbers[..], index.take()) {
            ([number], None) => (number, None),
            ([number], Some(inner)) if column.is_none() => (number, Some(inner)),
            ([row, number], None) => (row, Some(number.clone())),
            _ => {
                let shown = path.text(path.fields.len());
                let message = match column {
                    Some(_) => format!("`{shown}[...]` is not a list"),
                    None => format!("`{shown}` is not a list"),
                };
                return fail(path.span(), message);
            }
        };
        let own_fields = std::mem::take(&mut path.fields);
        if self.numbers.len() == 1 && inner.is_some() {
            *between = own_fields;
        } else {
            *fields = own_fields;
        }
        path.name = ast::Name { text: self.list.into(), span };
        (*index, *column) = (Some(own.clone()), inner.map(Box::new));
        Ok(())
    }
}

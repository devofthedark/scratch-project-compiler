//! Lists whose items are structs with lists in them, such as `Enemy[]` if each `Enemy` has a list of items.
//!
//! Scratch has a list for each field, so these are one struct that has them all: one with a list for each value, and a
//! list of lists for each list. In the code, `enemies[0].items` therefore becomes `enemies. items[0]`, where the space
//! says that the field is one of the list and not of an item. Scripts cannot write that themselves.

use std::borrow::Cow;

use super::{
    Checker, Expr, Field, FunctionId, HIDE, Held, Operand, Part, Parts, RowArg, SHOW, Source, Stmt, Stored,
    Struct, StructValue, Ty, Type, VarId, after, evaluate, has_call, item_first, loops, split_grid, store_in,
    text_of,
};
use crate::diagnostics::{Diagnostic, Result, Span, fail};
use crate::syntax::ast;

/// One value or list of an item, and where the ones of all items are.
struct Column {
    /// Its place among the parts of an item.
    own: std::ops::Range<usize>,
    /// The place of the lists for it among the parts of the whole list.
    all: std::ops::Range<usize>,
    /// For a list, the type of what is in it.
    rows: Option<Ty>,
}

/// What to do with an item. The number is used several times, so nothing that runs in between can change it.
enum Change {
    Add(Parts),
    Insert(Expr, Parts),
    Replace(Expr, Parts),
    Remove(Expr),
    Clear,
}

/// An item that a function changes, which is copied to variables before the call, and back after it.
pub(super) struct CopiedItem {
    pub ids: Vec<VarId>,
    list: Vec<VarId>,
    ty: Ty,
    index: Expr,
}

impl Checker<'_> {
    /// The type of a list of these, and whether it still counts as a list of them. That is not so for structs with lists.
    pub(super) fn list_type(&mut self, item: Ty, span: Span) -> Result<(Ty, bool)> {
        if !self.has_lists(item) || self.is_list_type(item) {
            self.check_items(item, span)?;
            return Ok((item, true));
        }
        let Ty::Struct(struct_index) = item else { unreachable!("only structs have lists in them") };
        if let Some(known) = self.structs.iter().position(|structure| structure.table == Some(struct_index)) {
            return Ok((Ty::Struct(known), false));
        }
        let mut fields = Vec::new();
        let mut parts: Vec<Part> = Vec::new();
        for Field { name, ty, is_list, .. } in self.structs[struct_index].fields.clone() {
            let (ty, is_list) = if is_list {
                (self.grid_type(ty), false)
            } else if self.is_list_type(ty) {
                let message = format!(
                    "the items of a list can have lists in them, but those cannot have any more, and `{name}` in \
                     `{}` does",
                    self.type_name(item)
                );
                return fail(span, message);
            } else {
                self.list_type(ty, span)?
            };
            parts.extend(self.parts(&format!(".{name}"), ty, is_list));
            fields.push(Field { name: format!(" {name}"), ty, is_list, default: None });
        }
        self.structs.push(Struct {
            name: format!("{}[]", self.type_name(item)),
            home: ast::Home::default(),
            span: Span { start: 0, end: 0 },
            fields,
            parts,
            table: Some(struct_index),
            ..Struct::default()
        });
        Ok((Ty::Struct(self.structs.len() - 1), false))
    }

    /// The type that is written like this in front of a name, and whether that is one of the items of a list.
    pub(super) fn written_type(
        &mut self,
        ty: &ast::TypeName,
        is_list: bool,
        span: Span,
    ) -> Result<(Ty, bool)> {
        let resolved = self.resolve(ty)?;
        if !is_list {
            return Ok((resolved, false));
        }
        self.list_type(resolved, ty.span().unwrap_or(span))
    }

    /// If this is the type of a list whose items are structs with lists in them, the type of these.
    pub(super) fn table_item(&self, ty: Ty) -> Option<Ty> {
        match ty {
            Ty::Struct(index) => self.structs[index].table.map(Ty::Struct),
            _ => None,
        }
    }

    /// Whether this is the type of a whole list, which includes lists of lists.
    pub(super) fn is_list_type(&self, ty: Ty) -> bool {
        self.grid_item(ty).is_some() || self.table_item(ty).is_some()
    }

    /// If this looks like a list whose items are structs with lists in them, its type.
    fn table(&self, expr: &ast::Expr) -> Option<Ty> {
        let (ty, is_list) = self.shape(expr)?;
        (!is_list && self.table_item(ty).is_some()).then_some(ty)
    }

    /// Whether this looks like a struct with a list in it, and not like a list.
    pub(super) fn looks_like_item(&self, expr: &ast::Expr) -> bool {
        self.shape(expr).is_some_and(|(ty, is_list)| !is_list && self.has_lists(ty) && !self.is_list_type(ty))
    }

    fn columns(&self, ty: Ty, own: usize, all: usize, columns: &mut Vec<Column>) {
        let Ty::Struct(index) = ty else { unreachable!("it is a list") };
        let item = &self.structs[self.structs[index].table.expect("it has structs in it")];
        let (mut own, mut all) = (own, all);
        for (own_field, field) in item.fields.iter().zip(&self.structs[index].fields) {
            let own_end = own + self.types(own_field.ty).len();
            let all_end = all + self.types(field.ty).len();
            if field.is_list || self.grid_item(field.ty).is_some() {
                columns.push(Column { own: own..own_end, all: all..all_end, rows: self.grid_item(field.ty) });
            } else {
                self.columns(field.ty, own, all, columns);
            }
            (own, all) = (own_end, all_end);
        }
    }

    fn all_columns(&self, ty: Ty) -> Vec<Column> {
        let mut columns = Vec::new();
        self.columns(ty, 0, 0, &mut columns);
        columns
    }

    /// A Scratch list with as many items as this one.
    pub(super) fn counted(&self, ty: Ty, ids: &[VarId]) -> VarId {
        let columns = self.all_columns(ty);
        let flat = columns.iter().find(|column| column.rows.is_none());
        flat.map_or_else(|| ids[columns[0].all.end - 1], |column| ids[column.all.start])
    }

    /// What copies an item to these variables and lists.
    pub(super) fn read_item(
        &mut self,
        ty: Ty,
        list: &[VarId],
        index: &Expr,
        to: &[VarId],
        span: Span,
    ) -> Vec<Stmt> {
        let mut statements = Vec::new();
        let (mut targets, mut lists) = (Vec::new(), Vec::new());
        for Column { own, all, rows } in self.all_columns(ty) {
            match rows {
                None => {
                    targets.extend_from_slice(&to[own]);
                    lists.extend_from_slice(&list[all]);
                }
                Some(item) => {
                    let grid = split_grid(item, &list[all]);
                    let args =
                        vec![RowArg::Value(Operand::One(index.clone())), RowArg::List(to[own].to_vec())];
                    statements.push(self.row_call("copy_row", &grid, args, span));
                }
            }
        }
        if !lists.is_empty() {
            let index = Box::new(index.clone());
            let value = match lists[..] {
                [list] => Operand::One(Expr::Item(list, index)),
                _ => Operand::Struct(StructValue::Item(lists, index)),
            };
            statements.insert(0, Stmt::Store(vec![Stored { ids: targets, value: Source::Value(value) }]));
        }
        statements
    }

    fn change(&mut self, ty: Ty, list: &[VarId], mut change: Change, span: Span) -> Vec<Stmt> {
        let columns = self.all_columns(ty);
        let (index, mut parts) = match change {
            Change::Add(ref mut parts) => (None, std::mem::take(parts)),
            Change::Insert(ref index, ref mut parts) | Change::Replace(ref index, ref mut parts) => {
                (Some(index.clone()), std::mem::take(parts))
            }
            Change::Remove(ref index) => (Some(index.clone()), Vec::new()),
            Change::Clear => {
                let empty = |id: &VarId| Stored { ids: vec![*id], value: Source::Items(Vec::new()) };
                return vec![Stmt::Store(list.iter().map(empty).collect())];
            }
        };
        let row = || index.clone().map(|index| RowArg::Value(Operand::One(index)));
        let mut lists = Vec::new();
        let mut values = Vec::new();
        let mut rows = Vec::new();
        for Column { own, all, rows: item } in columns {
            let found = parts.iter().position(|(range, _)| *range == own);
            let source = found.map(|found| parts.swap_remove(found).1);
            let Some(item) = item else {
                lists.extend_from_slice(&list[all]);
                values.extend(source.map(|source| match source {
                    Source::Value(value) => value,
                    _ => unreachable!("it is not a list"),
                }));
                continue;
            };
            let grid = split_grid(item, &list[all]);
            let mut args: Vec<RowArg> = row().into_iter().collect();
            args.extend(source.map(|source| match source {
                Source::List(lists) => RowArg::List(lists),
                source => {
                    let ids = self.temporary(item, true);
                    self.before.push(Stmt::Store(vec![Stored { ids: ids.clone(), value: source }]));
                    RowArg::List(ids)
                }
            }));
            let function = match change {
                Change::Add(_) => "add_row",
                Change::Insert(..) => "insert_row",
                Change::Replace(..) => "replace_row",
                _ => "remove_row",
            };
            rows.push(self.row_call(function, &grid, args, span));
        }
        if !lists.is_empty() {
            let order = (0..values.len()).collect();
            let value = if values.len() == 1 && lists.len() == 1 {
                values.swap_remove(0)
            } else {
                Operand::Struct(StructValue::New(values, order))
            };
            rows.insert(
                0,
                match (change, index) {
                    (Change::Add(_), _) => Stmt::Add(lists, value),
                    (Change::Insert(..), Some(index)) => Stmt::Insert(lists, index, value),
                    (Change::Replace(..), Some(index)) => Stmt::Replace(lists, index, value),
                    (_, index) => Stmt::Remove(lists, index.expect("it has a number")),
                },
            );
        }
        rows
    }

    /// Works out an item. If that calls something, `before` gets what puts it in variables.
    fn new_item(&mut self, expr: &ast::Expr, ty: Ty) -> Result<Parts> {
        let mut parts = Vec::new();
        if self.looks_like_list(expr) {
            let (expected, found) = (self.type_name(ty), text_of(expr));
            return fail(expr.span, format!("expected {expected}, found a list, `{found}`"));
        }
        self.store(expr, ty, 0, &mut parts)?;
        Ok(if has_call(expr) && !self.is_plain(expr) { self.put_away(parts, ty) } else { parts })
    }

    /// Whether this creates a struct from values that call nothing.
    fn is_plain(&self, expr: &ast::Expr) -> bool {
        match &expr.kind {
            ast::ExprKind::Call(call) if self.find_struct(&call.name.text).is_some() => {
                call.args.iter().all(|arg| !has_call(arg) || self.is_plain(arg))
            }
            ast::ExprKind::List(items) => items.iter().all(|item| !has_call(item) || self.is_plain(item)),
            _ => false,
        }
    }

    /// Puts an item in variables that only exist for this statement.
    fn put_away(&mut self, parts: Parts, ty: Ty) -> Parts {
        let ids = self.temporary(ty, false);
        self.before.push(store_in(&ids, parts));
        let mut kept = Vec::new();
        self.copy(&ids, ty, 0, &mut kept);
        kept
    }

    /// The number of an item, for several uses.
    fn kept_index(&mut self, (ty, ids): (Ty, &[VarId]), list: &str, index: &ast::Expr) -> Result<Expr> {
        let index = self.item_index(self.counted(ty, ids), list, index)?;
        Ok(self.fixed(index))
    }

    fn fixed(&mut self, index: Expr) -> Expr {
        if let Some(known) = evaluate(&Operand::One(index.clone())) {
            return known.one();
        }
        if matches!(index, Expr::Param(_)) {
            return index;
        }
        let ids = self.temporary(Ty::One(Type::Num), false);
        self.before.push(store_in(&ids, vec![(0..1, Source::Value(Operand::One(index)))]));
        Expr::Variable(ids[0])
    }

    /// Puts a whole item in variables and lists for this statement.
    pub(super) fn held_item(&mut self, expr: &ast::Expr) -> Result<Option<Held>> {
        let ast::ExprKind::Item { list, index } = &expr.kind else { return Ok(None) };
        let Some(ty) = self.table(list) else { return Ok(None) };
        let item = self.table_item(ty).expect("it is a list of structs");
        let held = self.held(list, None)?;
        let held = if has_call(index) { self.keep(held) } else { held };
        let index = self.kept_index((ty, &held.ids), &text_of(list), index)?;
        let ids = self.temporary(item, false);
        let mut statements = self.read_item(ty, &held.ids, &index, &ids, expr.span);
        self.before.append(&mut statements);
        self.copied_items.push(CopiedItem { ids: ids.clone(), list: held.ids, ty, index });
        Ok(Some(Held { ids, ty: item, is_list: false }))
    }

    /// The same as a value.
    pub(super) fn item_value(&mut self, expr: &ast::Expr) -> Result<Option<(Operand, Ty)>> {
        let (before, held) = self.capture(|checker| checker.held_item(expr))?;
        Ok(held.map(|held| (after(before, Operand::Struct(StructValue::Variables(held.ids))), held.ty)))
    }

    /// What copies an item back that a function has changed.
    pub(super) fn write_back(&mut self, item: CopiedItem, span: Span) -> Vec<Stmt> {
        let CopiedItem { ids, list, ty, index } = item;
        let mut parts = Vec::new();
        self.copy(&ids, self.table_item(ty).expect("it is a list of structs"), 0, &mut parts);
        self.change(ty, &list, Change::Replace(index, parts), span)
    }

    /// A call that changes such a list, or nothing if it is about something else.
    pub(super) fn table_command(&mut self, call: &ast::Call) -> Result<Option<Vec<Stmt>>> {
        let first = &call.args[0];
        let Some(ty) = self.table(first) else { return Ok(None) };
        if !["add", "insert", "remove", "clear"].contains(&call.name.text.as_str()) {
            return Ok(None);
        }
        let args = self.list_args(call)?;
        let name = text_of(first);
        // If it is not a variable, the caller has the error.
        let Some(path) = first.path() else { return Ok(None) };
        self.check_can_change(&path.name)?;
        let list = self.held(first, None)?.ids;
        let item = self.table_item(ty).expect("it is a list of structs");
        let change = match (call.name.text.as_str(), args) {
            ("add", [value]) => Change::Add(self.new_item(value, item)?),
            ("insert", [index, value]) => {
                let index = self.list_index(&name, index)?;
                let index = self.fixed(index);
                Change::Insert(index, self.new_item(value, item)?)
            }
            ("remove", [index]) => Change::Remove(self.kept_index((ty, &list), &name, index)?),
            _ => Change::Clear,
        };
        Ok(Some(self.change(ty, &list, change, call.name.span)))
    }

    /// `list[index] = value` for a whole item, or nothing if the place is something else.
    pub(super) fn set_item(
        &mut self,
        place: &ast::Place,
        op: Option<ast::BinaryOp>,
        value: &ast::Expr,
    ) -> Result<Option<Vec<Stmt>>> {
        let ast::Place { path, index: Some(index), column: None, fields, .. } = place else {
            return Ok(None);
        };
        let list = path.expr();
        let Some(ty) = self.table(&list).filter(|_| fields.is_empty()) else { return Ok(None) };
        self.check_can_change(&path.name)?;
        let name = text_of(&list);
        let item = self.table_item(ty).expect("it is a list of structs");
        if op.is_some() {
            self.check_changes_number(item, path.span(), &format!("{name}[...]"))?;
        }
        let ids = self.held(&list, None)?.ids;
        let index = self.kept_index((ty, &ids), &name, index)?;
        let parts = self.new_item(value, item)?;
        Ok(Some(self.change(ty, &ids, Change::Replace(index, parts), path.span())))
    }

    /// Adds what the parts of such a list become if it has these items.
    pub(super) fn store_items(
        &mut self,
        ty: Ty,
        items: &[ast::Expr],
        span: Span,
        start: usize,
        out: &mut Parts,
    ) -> Result<()> {
        let item = self.table_item(ty).expect("it is a list of structs");
        let is_written_out =
            |parts: &Parts| parts.iter().all(|(_, source)| !matches!(source, Source::List(_)));
        let mut checked: Vec<Parts> = Vec::new();
        for expr in items {
            let parts = self.new_item(expr, item)?;
            // The next one can change what is in the lists.
            checked.push(if is_written_out(&parts) { parts } else { self.put_away(parts, item) });
        }
        if !checked.iter().all(is_written_out) {
            // Put together one after the other.
            let ids = self.temporary(ty, false);
            let mut empty = self.change(ty, &ids, Change::Clear, span);
            self.before.append(&mut empty);
            for parts in checked {
                let mut added = self.change(ty, &ids, Change::Add(parts), span);
                self.before.append(&mut added);
            }
            self.copy(&ids, ty, start, out);
            return Ok(());
        }
        for Column { own, all, rows } in self.all_columns(ty) {
            let mut values = Vec::new();
            let mut ends = Vec::new();
            for parts in &mut checked {
                let found = parts.iter().position(|(range, _)| *range == own).expect("each part has a value");
                match parts.swap_remove(found).1 {
                    Source::Value(value) => values.push(value),
                    Source::Items(mut items) => {
                        values.append(&mut items);
                        ends.push(Operand::One(Expr::Number(values.len() as f64)));
                    }
                    Source::List(_) => unreachable!("these are written out"),
                }
            }
            let (from, to) = (start + all.start, start + all.end);
            if rows.is_some() {
                out.push((from..to - 1, Source::Items(values)));
                out.push((to - 1..to, Source::Items(ends)));
            } else {
                out.push((from..to, Source::Items(values)));
            }
        }
        Ok(())
    }

    fn has_tables(&self) -> bool {
        self.structs.iter().any(|structure| structure.table.is_some())
    }

    /// The same code, with the numbers of items behind the fields where these are lists.
    pub(super) fn moved<'e>(&self, expr: &'e ast::Expr) -> Cow<'e, ast::Expr> {
        if self.has_tables() { Cow::Owned(self.move_index(expr)) } else { Cow::Borrowed(expr) }
    }

    /// The same for the statements that have no others in them.
    pub(super) fn moved_statement<'s>(&self, statement: &'s ast::Stmt) -> Cow<'s, ast::Stmt> {
        use ast::StmtKind::{Assign, Call, Constant, Declare, Return};
        if !self.has_tables()
            || !matches!(
                statement.kind,
                Declare { .. } | Constant { .. } | Assign { .. } | Call(_) | Return(Some(_))
            )
        {
            return Cow::Borrowed(statement);
        }
        let mut statement = statement.clone();
        match &mut statement.kind {
            Declare { value, .. } | Constant { value, .. } | Return(Some(value)) => {
                *value = self.move_index(value)
            }
            Assign { place, value, .. } => {
                self.move_place(place);
                *value = self.move_index(value);
            }
            Call(call) => self.move_args(call),
            _ => {}
        }
        Cow::Owned(statement)
    }

    fn move_args(&self, call: &mut ast::Call) {
        call.args.iter_mut().for_each(|arg| *arg = self.move_index(arg));
        // These can take one field of all items.
        let name = call.name.text.as_str();
        if (["contains", "index_of", SHOW, HIDE].contains(&name) || self.reads_fields(name))
            && let Some(first) = call.args.first_mut()
        {
            self.name_columns(first);
        }
    }

    /// Turns `list.field` into the field of the list.
    fn name_columns(&self, expr: &mut ast::Expr) {
        if let ast::ExprKind::Field { object, field } = &mut expr.kind {
            self.name_columns(object);
            if self.table(object).is_some() {
                *field = column_name(field);
            }
        }
    }

    fn move_index(&self, expr: &ast::Expr) -> ast::Expr {
        use ast::ExprKind::{Binary, Call, Choose, Field, Item, List, Negate, Not, Switch};
        let mut expr = expr.clone();
        match &mut expr.kind {
            List(items) => items.iter_mut().for_each(|item| *item = self.move_index(item)),
            Call(call) => self.move_args(call),
            Negate(value) | Not(value) => **value = self.move_index(value),
            Binary { left, right, .. } => {
                **left = self.move_index(left);
                **right = self.move_index(right);
            }
            Choose { condition, yes, no } => {
                for value in [condition, yes, no] {
                    **value = self.move_index(value);
                }
            }
            Switch { value, cases, otherwise } => {
                **value = self.move_index(value);
                for case in cases {
                    case.values.iter_mut().for_each(|value| *value = self.move_index(value));
                    case.value = self.move_index(&case.value);
                }
                otherwise.iter_mut().for_each(|value| **value = self.move_index(value));
            }
            Item { list, index } => {
                **list = self.move_index(list);
                **index = self.move_index(index);
            }
            Field { object, field } => {
                **object = self.move_index(object);
                if let Item { list, index } = &object.kind
                    && let Some(ty) = self.table(list)
                    && self.field(ty, &column_name(field)).is_ok()
                {
                    let kind = Field { object: list.clone(), field: column_name(field) };
                    let list = ast::Expr { kind, span: list.span.to(field.span), depth: object.depth };
                    expr.kind = Item { list: Box::new(list), index: index.clone() };
                }
            }
            _ => {}
        }
        expr
    }

    fn move_place(&self, place: &mut ast::Place) {
        let ast::Place { path, index, column, between, fields } = place;
        let Some(index) = index else { return };
        *index = self.move_index(index);
        if let Some(column) = column {
            **column = self.move_index(column);
        }
        let names = if column.is_some() { between } else { fields };
        while let Some(name) = names.first()
            && let Some(ty) = self.table(&path.expr())
            && self.field(ty, &column_name(name)).is_ok()
        {
            path.fields.push(column_name(name));
            names.remove(0);
        }
    }

    /// Fails if the second number in `list[0].field[0]` has nothing to belong to.
    pub(super) fn check_between(&self, place: &ast::Place) -> Result<()> {
        let list = place.path.expr();
        if let Some(item) = self.table(&list).and_then(|ty| self.table_item(ty)) {
            // For the error if there is none.
            place
                .between
                .iter()
                .chain(&place.fields)
                .take(1)
                .try_for_each(|name| self.field(item, name).map(|_| ()))?;
        }
        let Some(name) = place.between.last() else { return Ok(()) };
        let Some((mut ty, is_list)) = self.shape(&list) else { return Ok(()) };
        if !is_list {
            let Some(item) = self.table_item(ty) else { return Ok(()) };
            ty = item;
        }
        let mut is_list = false;
        for field in &place.between {
            let (_, found) = self.field(ty, field)?;
            (ty, is_list) = (found.ty, found.is_list);
        }
        debug_assert!(!is_list, "it was moved");
        let shown = format!("{}[...]{}", text_of(&list), ast::fields_text(&place.between));
        fail(name.span, self.no_list(&shown, ty))
    }

    /// Fails if a field of an item comes without its number.
    pub(super) fn check_item_first(&self, expr: &ast::Expr) -> Result<()> {
        let ast::ExprKind::Field { object, field } = &expr.kind else { return Ok(()) };
        self.check_item_first(object)?;
        if self.table(object).is_some() && !field.text.starts_with(' ') {
            return fail(expr.span, item_first(&text_of(object), std::slice::from_ref(field)));
        }
        Ok(())
    }

    /// If this is a list whose items have lists in them, a field of these that has none.
    pub(super) fn first_column(&self, expr: &ast::Expr) -> Option<String> {
        let Ty::Struct(index) = self.table(expr)? else { return None };
        let fields = &self.structs[index].fields;
        let field = fields.iter().find(|field| field.is_list).unwrap_or(&fields[0]);
        Some(field.name.trim_start().into())
    }

    /// Shows places like the script does, with the number of the item before its fields.
    pub(super) fn as_written(&self, mut error: Diagnostic) -> Diagnostic {
        let has_tables = self.has_tables();
        let parts = error.message.split('`').enumerate().map(|(index, part)| match index % 2 {
            1 if has_tables => loops::item_as_written(&place_as_written(part)),
            1 => loops::item_as_written(part),
            _ => part.into(),
        });
        error.message = parts.collect::<Vec<String>>().join("`");
        error
    }

    /// Uses the item behind this value for a `ref` parameter, if it is one.
    pub(super) fn item_to_change(
        &mut self,
        value: &mut StructValue,
        call: Span,
        (function, place, span): (FunctionId, usize, Span),
    ) {
        let StructValue::After(statements, inner) = value else { return };
        let StructValue::Variables(ids) = &**inner else { return };
        let Some(found) = self.copied_items.iter().position(|item| item.ids == *ids) else { return };
        self.before.append(statements);
        *value = StructValue::Variables(ids.clone());
        if self.statement_call == Some(call.start) {
            let item = self.copied_items.swap_remove(found);
            self.changed_items.push(item);
        } else {
            self.copied_rows.push((function, place, span));
        }
    }
}

/// Turns `list. field[0]` into `list[0].field`.
fn place_as_written(code: &str) -> String {
    let mut code = code.to_owned();
    while let Some(dot) = code.find(". ").filter(|_| !code.contains('"')) {
        let path = &code[dot..];
        let end = path.find(|c: char| !c.is_alphanumeric() && !"_. ".contains(c)).unwrap_or(path.len()) + dot;
        let index = match code[end..].starts_with('[') {
            true => code[end..].find(']').map_or(end, |length| end + length + 1),
            false => end,
        };
        let moved = format!("{}{}{}", &code[..dot], &code[end..index], code[dot..end].replace(' ', ""));
        code.replace_range(..index, &moved);
    }
    code
}

/// The name that a list has for this field of its items.
fn column_name(field: &ast::Name) -> ast::Name {
    ast::Name { text: format!(" {}", field.text.trim_start()), span: field.span }
}

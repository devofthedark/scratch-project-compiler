//! Structs for every type, such as `struct Pair<A, B> { A first; B second; }`.
//!
//! The struct as it is declared is a template, which has no fields yet and is never the type of anything. There is a
//! version of it for each `Pair<num, str>` in the script, which is a struct like any other.
//!
//! `Pair(1, "a")` does not say which version it creates. Before a statement is checked, `note_new` works that out from the
//! values and from what the place needs, and leaves it in the call.

use std::rc::Rc;

use super::generics::{HERE, Known};
use super::homes::Kind;
use super::{Checker, Field, LIST_FUNCTIONS, Operand, Readable, Struct, Taken, Ty, Type, check_reserved};
use crate::diagnostics::{Diagnostic, Result, Span, fail};
use crate::syntax::ast::{self, BinaryOp, ExprKind, File, StmtKind, TypeName};

/// How many types can be in each other, as in `Box<Box<num>>`. A function that calls itself with `Box(value)` would go on
/// forever otherwise.
const MAX_DEPTH: usize = 20;
/// The same for all versions of a script.
const MAX_VERSIONS: usize = 1000;

/// Which version of a template a struct is.
#[derive(Debug, Clone)]
pub(super) struct Version {
    pub template: usize,
    pub types: Vec<Ty>,
    depth: usize,
}

/// A type that a sprite and the scripts that read its variables both know. They can have different positions for the same
/// version.
#[derive(Debug, Clone)]
pub(super) enum SharedType {
    Same(Ty),
    Version(usize, Vec<SharedType>),
}

/// What a value has to be: its type, and whether it is a list of these.
type Expected = Option<(Ty, bool)>;

/// The type of `ty` in the script of a sprite, if the stage's script knows it too. `count` is how many structs that has.
pub(super) fn shared_type(structs: &[Struct], ty: Ty, count: usize, enums: usize) -> Option<SharedType> {
    match ty {
        Ty::One(_) => Some(SharedType::Same(ty)),
        Ty::Enum(index) => (index < enums).then_some(SharedType::Same(ty)),
        Ty::Struct(index) => match &structs[index].version {
            Some(Version { template, types, .. }) => {
                let types = types.iter().map(|ty| shared_type(structs, *ty, count, enums));
                (*template < count).then_some(SharedType::Version(*template, types.collect::<Option<_>>()?))
            }
            None => (index < count).then_some(SharedType::Same(ty)),
        },
    }
}

impl Checker<'_> {
    /// Adds a struct for every type. What its fields start from is only checked for the types that something uses it
    /// with, unless the field always has the same type.
    pub(super) fn declare_template(&mut self, structure: &ast::Struct) -> Result<()> {
        let name = &structure.name;
        for (index, ty) in structure.types.iter().enumerate() {
            check_reserved(ty, &["__"])?;
            if structure.types[..index].iter().any(|other| other.text == ty.text) {
                return fail(ty.span, format!("`{}` is there already", ty.text));
            }
            let is_type = self.find_struct(&ty.text).is_some()
                || self.find_enum(&ty.text).is_some()
                || self.declares(&ty.text, Kind::Struct);
            if is_type {
                let message =
                    format!("there is a type `{0}` already, so `{0}` cannot stand for any type", ty.text);
                return fail(ty.span, message);
            }
            if !structure.fields.iter().any(|field| field.ty.mentions(&ty.text)) {
                let message = format!("no field uses `{0}`, as in `{0} value;`", ty.text);
                return fail(ty.span, message);
            }
        }
        for field in &structure.fields {
            self.check_written(&field.ty, &structure.types)?;
            let names = field.ty.names();
            let is_open = structure.types.iter().any(|ty| names.iter().any(|name| name.text == ty.text));
            if let Some(value) = field.default.as_ref().filter(|_| !is_open) {
                let created = self.created.clone();
                let (ty, is_list) = self.written_type(&field.ty, field.is_list, field.name.span)?;
                self.field_start(field, value, ty, is_list)?;
                self.created = created;
            }
        }
        let mut structure = structure.clone();
        structure.home = self.home;
        self.structs.push(Struct {
            name: name.text.clone(),
            home: self.home,
            span: name.span,
            template: Some(Rc::new(structure)),
            ..Struct::default()
        });
        Ok(())
    }

    /// Fails if a type in a template does not exist. `types` are the names that stand for any.
    fn check_written(&mut self, ty: &TypeName, types: &[ast::Name]) -> Result<()> {
        match ty {
            TypeName::Named(name) if types.iter().any(|ty| ty.text == name.text) => Ok(()),
            TypeName::Plain(_) | TypeName::Named(_) => self.resolve(ty).map(|_| ()),
            TypeName::Grid(row) => self.check_written(row, types),
            TypeName::Of(name, args) => {
                if types.iter().any(|ty| ty.text == name.text) {
                    return fail(name.span, no_types_for(&name.text));
                }
                self.find_template(name, args.len())?;
                args.iter().try_for_each(|arg| self.check_written(arg, types))
            }
        }
    }

    pub(super) fn is_template(&self, index: usize) -> bool {
        self.structs[index].template.is_some()
    }

    fn has_templates(&self) -> bool {
        self.structs.iter().any(|structure| structure.template.is_some())
    }

    /// How the script writes this template, as in `Pair<A, B>`.
    pub(super) fn template_name(&self, index: usize) -> String {
        let structure = &self.structs[index];
        let types = structure.template.iter().flat_map(|template| &template.types);
        let types: Vec<&str> = types.map(|ty| ty.text.as_str()).collect();
        format!("{}<{}>", structure.name, types.join(", "))
    }

    /// The name that creates this struct, without the types.
    pub(super) fn short_name(&self, index: usize) -> &str {
        let structure = &self.structs[index];
        &structure.version.as_ref().map_or(structure, |version| &self.structs[version.template]).name
    }

    /// The template with this name, which has to take as many types.
    fn find_template(&mut self, name: &ast::Name, count: usize) -> Result<usize> {
        let Some(index) = self.find_struct(&name.text) else {
            if self.find_enum(&name.text).is_some() {
                return fail(name.span, no_types_for(&name.text));
            }
            // For the error.
            self.resolve(&TypeName::Named(name.clone()))?;
            unreachable!("there is no type with that name");
        };
        let Some(template) = &self.structs[index].template else {
            return fail(name.span, no_types_for(&name.text));
        };
        let expected = template.types.len();
        if expected != count {
            let types = if expected == 1 { "type" } else { "types" };
            let message = format!(
                "`{}` takes {expected} {types}, as in `{}`, and not {count}",
                name.text,
                self.template_name(index)
            );
            return fail(name.span, message);
        }
        Ok(index)
    }

    /// The type `name<args>`.
    pub(super) fn version_type(&mut self, name: &ast::Name, args: &[TypeName]) -> Result<Ty> {
        if self.type_names.iter().any(|(other, _)| *other == name.text) {
            return fail(name.span, no_types_for(&name.text));
        }
        let template = self.find_template(name, args.len())?;
        let types = args.iter().map(|arg| self.resolve(arg)).collect::<Result<Vec<Ty>>>()?;
        self.struct_version(template, types, name.span).map(Ty::Struct)
    }

    fn find_version(&self, template: usize, types: &[Ty]) -> Option<usize> {
        self.structs.iter().position(|structure| {
            structure
                .version
                .as_ref()
                .is_some_and(|version| version.template == template && version.types == types)
        })
    }

    /// The version of a template for these types. `span` is what needs it.
    fn struct_version(&mut self, template: usize, types: Vec<Ty>, span: Span) -> Result<usize> {
        if let Some(index) = self.find_version(template, &types) {
            return Ok(index);
        }
        let depth = |ty: &Ty| match ty {
            Ty::Struct(index) => self.structs[*index].version.as_ref().map_or(0, |version| version.depth),
            _ => 0,
        };
        let depth = 1 + types.iter().map(depth).max().unwrap_or(0);
        let versions = self.structs.iter().filter(|structure| structure.version.is_some());
        if depth > MAX_DEPTH || versions.count() >= MAX_VERSIONS {
            let message = format!(
                "there are too many types in each other here, starting with `{}`; does a function call itself with a \
                 new one each time?",
                self.short_name(template)
            );
            return fail(span, message);
        }
        let Struct { template: structure, home, .. } = &self.structs[template];
        let (structure, home) = (structure.clone().expect("it is a template"), *home);
        let names = structure.types.iter().map(|name| name.text.clone()).zip(types.iter().copied());
        let (names, visible) = (names.collect(), self.visible.clone());
        let (outside, is_hoisting) = (self.home, std::mem::replace(&mut self.is_hoisting, true));
        self.home = home;
        let created = self.created.clone();
        let made = self.apart(names, visible, (false, home.file.from_stage), |checker| {
            checker.seeing_constants(|checker| checker.checked_fields(&structure))
        });
        // What the defaults create is only needed if something uses this struct.
        self.created = created;
        (self.home, self.is_hoisting) = (outside, is_hoisting);
        let (fields, parts) = made.map_err(|error| self.in_template(error, template, &types, span))?;
        let shown: Vec<String> = types.iter().map(|ty| self.type_name(*ty)).collect();
        self.structs.push(Struct {
            name: format!("{}<{}>", structure.name.text, shown.join(", ")),
            home,
            span: structure.name.span,
            fields,
            parts,
            version: Some(Version { template, types, depth }),
            ..Struct::default()
        });
        let index = self.structs.len() - 1;
        if self.has_generics() {
            // See `create_list_types`. It is an error for structs whose lists have lists in them.
            let _ = self.whole_list_type(Ty::Struct(index), span);
        }
        Ok(index)
    }

    /// Creates the type of a list with these items, if it needs one of its own, and otherwise that of a list with rows.
    fn whole_list_type(&mut self, item: Ty, span: Span) -> Result<()> {
        if self.is_list_type(item) {
            return Ok(());
        }
        if self.has_lists(item) {
            self.list_type(item, span)?;
        } else {
            self.grid_type(item);
        }
        Ok(())
    }

    /// An error in the fields of a version, which says what the types are.
    fn in_template(&self, mut error: Diagnostic, template: usize, types: &[Ty], span: Span) -> Diagnostic {
        let structure = &self.structs[template];
        let names = &structure.template.as_ref().expect("it is a template").types;
        if !error.message.contains(HERE) {
            error.message += &self.here(names, types);
        }
        if structure.home.file.from_stage && !self.from_stage {
            // The code is in another file.
            let name = &structure.name;
            error = Diagnostic {
                span,
                message: format!("`{name}` in the stage's script does not work with this: {}", error.message),
            };
        }
        error
    }

    /// The struct that a call creates. Nothing if it is something else, or if it is not clear which version it is.
    pub(super) fn struct_of(&self, call: &ast::Call) -> Option<usize> {
        let index = self.find_struct(&call.name.text)?;
        call.made.get().or(Some(index).filter(|index| !self.is_template(*index)))
    }

    /// The same for a call with the name of a struct, with an error if it is not clear.
    pub(super) fn created_struct(&mut self, call: &ast::Call) -> Result<usize> {
        if let Some(index) = self.struct_of(call) {
            return Ok(index);
        }
        let index = self.find_struct(&call.name.text).expect("it has the name of a struct");
        let template = self.structs[index].template.clone().expect("the others are clear");
        let is_plain = call.labels.iter().all(Option::is_none)
            && template.fields.iter().all(|field| field.default.is_none());
        if call.args.len() > template.fields.len() || is_plain && call.args.len() < template.fields.len() {
            let (name, example) = (&call.name.text, self.example(index));
            return fail(call.name.span, format!("`{name}` needs a value for each field, as in `{example}`"));
        }
        for label in call.labels.iter().flatten() {
            if !template.fields.iter().any(|field| field.name.text == label.text) {
                let fields = template.fields.iter().map(|field| format!("`{}`", field.name.text));
                let fields = fields.collect::<Vec<_>>().join(" and ");
                let message = format!("`{}` has no field `{}`; it has {fields}", call.name.text, label.text);
                return fail(label.span, message);
            }
        }
        // One of the values can be the mistake.
        for (position, (arg, label)) in call.args.iter().zip(&call.labels).enumerate() {
            let field = match label {
                Some(label) => template.fields.iter().find(|field| field.name.text == label.text),
                None => template.fields.get(position),
            };
            if let Some(ast::Field { ty: TypeName::Named(ty), is_list: false, name, .. }) = field
                && template.types.iter().any(|other| other.text == ty.text)
                && self.looks_like_list(arg)
            {
                let message = format!(
                    "`{0}` cannot stand for a list; a struct with `{0}[] {1};` could have this one",
                    ty.text, name.text
                );
                return fail(arg.span, message);
            }
            if !matches!(arg.kind, ExprKind::List(_)) && self.guess(arg).is_none() {
                self.value(arg)?;
            }
        }
        let fields: Vec<&str> = template.fields.iter().map(|field| field.name.text.as_str()).collect();
        let types = vec!["num"; template.types.len()].join(", ");
        let message = format!(
            "it is not clear which types this `{0}` is for; write them down, as in `{0}<{types}>({1})`",
            call.name.text,
            fields.join(", ")
        );
        fail(call.name.span, message)
    }

    /// Fails if a call has types that it cannot have.
    pub(super) fn check_types(&self, call: &ast::Call) -> Result<()> {
        if call.types.is_empty() || call.made.get().is_some() {
            return Ok(());
        }
        let name = &call.name;
        let message = if self.find_struct(&name.text).is_some() {
            no_types_for(&name.text)
        } else if self.is_generic(&name.text) {
            format!("`{0}` finds out its types from its values, so write `{0}(...)`", name.text)
        } else {
            format!(
                "there is no struct `{}`; if this is a comparison, put brackets around the part with the `<`",
                name.text
            )
        };
        fail(name.span, message)
    }

    /// The type that this is if the names stand for these, without creating anything. The code is in `file`.
    pub(super) fn known_type(
        &self,
        ty: &TypeName,
        is_list: bool,
        names: &[(&str, Option<Ty>)],
        file: File,
    ) -> Option<(Ty, bool)> {
        let one = |ty: &TypeName| self.known_type(ty, false, names, file).map(|(ty, _)| ty);
        let list_of = |is_right: &dyn Fn(&Struct) -> bool| {
            self.structs.iter().position(is_right).map(|index| (Ty::Struct(index), false))
        };
        let found = match ty {
            TypeName::Plain(ty) => Ty::One(*ty),
            TypeName::Named(name) => match names.iter().find(|(other, _)| *other == name.text) {
                Some((_, ty)) => (*ty)?,
                None => match self.find_struct_for(file, &name.text) {
                    Some(index) => Ty::Struct(index),
                    None => Ty::Enum(self.find_enum_for(file, &name.text)?),
                },
            },
            TypeName::Of(name, args) => {
                let types = args.iter().map(one).collect::<Option<Vec<Ty>>>()?;
                Ty::Struct(self.find_version(self.find_struct_for(file, &name.text)?, &types)?)
            }
            TypeName::Grid(row) => {
                let item = one(row)?;
                return list_of(&|other| other.grid == Some(item));
            }
        };
        match found {
            Ty::Struct(index) if is_list && self.has_lists(found) => {
                list_of(&|other| other.table == Some(index))
            }
            _ => Some((found, is_list)),
        }
    }

    /// Notes what names of types stand for if something with this type gets a value with the other one. Returns whether
    /// that can be right. The code with the names is in `file`.
    pub(super) fn note_types(
        &self,
        types: &[ast::Name],
        known: &mut Known,
        (ty, is_list): (&TypeName, bool),
        (found, found_list): (Ty, bool),
        file: File,
    ) -> bool {
        if !types.iter().any(|name| ty.mentions(&name.text)) {
            return true;
        }
        if is_list {
            let item = if found_list { Some(found) } else { self.table_item(found) };
            return item.is_some_and(|item| self.note_types(types, known, (ty, false), (item, false), file));
        }
        if found_list {
            return false;
        }
        match ty {
            TypeName::Plain(_) => true,
            TypeName::Grid(row) => self
                .grid_item(found)
                .is_some_and(|item| self.note_types(types, known, (row, false), (item, false), file)),
            TypeName::Named(name) => {
                let index = types.iter().position(|other| other.text == name.text).expect("it is one");
                // A type stands for the items of lists too, and only some lists can be items.
                if self.is_list_type(found) {
                    return false;
                }
                *known[index].get_or_insert(found) == found
            }
            TypeName::Of(name, args) => {
                let Ty::Struct(index) = found else { return false };
                let Some(version) = &self.structs[index].version else { return false };
                self.find_struct_for(file, &name.text) == Some(version.template)
                    && args.iter().zip(&version.types).all(|(arg, found)| {
                        self.note_types(types, known, (arg, false), (*found, false), file)
                    })
            }
        }
    }

    /// Notes which structs a statement creates, but not the ones in the statements in it.
    pub(super) fn note_statement(&mut self, statement: &ast::Stmt) -> Result<()> {
        if self.in_library || !self.has_templates() {
            return Ok(());
        }
        match &statement.kind {
            StmtKind::Declare { ty, is_list, value, name, .. }
            | StmtKind::Constant { ty, is_list, value, name } => {
                // If there is an error in the type, that comes when it is checked.
                let ty = ty.as_ref().and_then(|ty| self.written_type(ty, *is_list, name.span).ok());
                self.note_new(value, ty)?;
            }
            StmtKind::Assign { place, value, .. } => {
                let mut target = place.path.expr();
                let item = |list: ast::Expr, index: &ast::Expr| ast::Expr {
                    span: list.span,
                    depth: list.depth.max(index.depth) + 1,
                    kind: ExprKind::Item { list: Box::new(list), index: Box::new(index.clone()) },
                };
                let field = |object: ast::Expr, field: &ast::Name| ast::Expr {
                    span: object.span,
                    depth: object.depth + 1,
                    kind: ExprKind::Field { object: Box::new(object), field: field.clone() },
                };
                if let Some(index) = &place.index {
                    self.note_new(index, Some((Ty::One(Type::Num), false)))?;
                    target = place.between.iter().fold(item(target, index), field);
                }
                if let Some(column) = &place.column {
                    self.note_new(column, Some((Ty::One(Type::Num), false)))?;
                    target = item(target, column);
                }
                target = place.fields.iter().fold(target, field);
                let expected = self.guess(&target);
                self.note_new(value, expected)?;
            }
            StmtKind::Call(call) => {
                self.note_call(call, None)?;
            }
            StmtKind::Return(Some(value)) => {
                let current = self.current.as_ref();
                let expected = current.and_then(|current| Some((current.returns?, current.returns_list)));
                self.note_new(value, expected)?;
            }
            StmtKind::If { condition: value, .. }
            | StmtKind::While { condition: value, .. }
            | StmtKind::DoWhile { condition: value, .. }
            | StmtKind::Repeat { count: value, .. } => {
                self.note_new(value, None)?;
            }
            StmtKind::ForEach(each) => {
                self.note_new(&each.list, None)?;
                each.end.iter().try_for_each(|end| self.note_new(end, None).map(|_| ()))?;
            }
            StmtKind::Switch { value, cases, .. } => {
                self.note_new(value, None)?;
                let expected = self.guess(value);
                let mut values = cases.iter().flat_map(|case| &case.values);
                values.try_for_each(|value| self.note_new(value, expected).map(|_| ()))?;
            }
            // The condition of a `for` can use its variable, so that comes later.
            StmtKind::For { .. }
            | StmtKind::Labeled { .. }
            | StmtKind::Return(None)
            | StmtKind::Break(_)
            | StmtKind::Continue(_) => {}
        }
        Ok(())
    }

    /// The same for one value. `expected` is what it has to be, if that is known. Returns whether the type of everything
    /// in it is clear.
    pub(super) fn note_new(&mut self, expr: &ast::Expr, expected: Expected) -> Result<bool> {
        if self.in_library || !self.has_templates() {
            return Ok(true);
        }
        Ok(match &expr.kind {
            ExprKind::Number { .. }
            | ExprKind::Text(_)
            | ExprKind::Bool(_)
            | ExprKind::Variable(_)
            | ExprKind::Nothing => true,
            ExprKind::List(items) => {
                let expected = expected.and_then(|(ty, is_list)| match self.table_item(ty) {
                    _ if is_list => Some((ty, false)),
                    Some(item) => Some((item, false)),
                    None => self.grid_item(ty).map(|item| (item, true)),
                });
                let items: Vec<&ast::Expr> = items.iter().collect();
                let is_clear = self.note_same(&items, expected)?;
                let first = items.iter().find_map(|item| self.guess(item));
                if let Some((item, is_list)) = first
                    && (is_list || self.has_lists(item))
                {
                    // For `guess`. If there is an error, that comes when it is checked.
                    let _ = self.whole_list_type(item, expr.span);
                }
                is_clear && (expected.is_some() || !items.is_empty())
            }
            ExprKind::Item { list, index } => self.note_new(list, None)? & self.note_new(index, None)?,
            ExprKind::Field { object, .. } => self.note_new(object, None)?,
            ExprKind::Negate(value) | ExprKind::Not(value) => self.note_new(value, None)?,
            ExprKind::Binary { op: BinaryOp::Equal | BinaryOp::NotEqual, left, right } => {
                self.note_same(&[left, right], None)?
            }
            ExprKind::Binary { left, right, .. } => {
                self.note_new(left, None)? & self.note_new(right, None)?
            }
            ExprKind::Choose { condition, yes, no } => {
                self.note_new(condition, None)?;
                self.note_same(&[yes, no], expected)?
            }
            ExprKind::Switch { value, cases, otherwise } => {
                self.note_new(value, None)?;
                let found = self.guess(value);
                for value in cases.iter().flat_map(|case| &case.values) {
                    self.note_new(value, found)?;
                }
                let values = cases.iter().map(|case| &case.value).chain(otherwise.as_deref());
                self.note_same(&values.collect::<Vec<_>>(), expected)?
            }
            ExprKind::Default(value, file) => {
                let file = File { from_stage: file.from_stage || self.file().from_stage, ..*file };
                self.in_file(file, |checker| {
                    checker.seeing_constants(|checker| checker.note_new(value, expected))
                })?
            }
            ExprKind::Call(call) => self.note_call(call, expected)?,
        })
    }

    /// The same for values that all have the same type. If that is not known, the clear ones show it for the others.
    fn note_same(&mut self, values: &[&ast::Expr], expected: Expected) -> Result<bool> {
        let mut unclear = Vec::new();
        for value in values {
            if !self.note_new(value, expected)? {
                unclear.push(*value);
            }
        }
        if unclear.is_empty() || expected.is_some() {
            return Ok(unclear.is_empty());
        }
        let Some(found) = values.iter().find_map(|value| self.guess(value)) else { return Ok(false) };
        let mut is_clear = true;
        for value in unclear {
            is_clear &= self.note_new(value, Some(found))?;
        }
        Ok(is_clear)
    }

    fn note_call(&mut self, call: &ast::Call, expected: Expected) -> Result<bool> {
        call.made.set(None);
        let Some(index) = self.find_struct(&call.name.text) else {
            self.note_function_call(call)?;
            return Ok(true);
        };
        if !self.is_template(index) {
            self.note_fields(call, index, &call.args.iter().collect::<Vec<_>>())?;
            return Ok(true);
        }
        let is_version = |ty: Ty| match ty {
            Ty::Struct(other) => {
                self.structs[other].version.as_ref().is_some_and(|version| version.template == index)
            }
            _ => false,
        };
        let made = if !call.types.is_empty() {
            match self.version_type(&call.name, &call.types)? {
                Ty::Struct(made) => Some(made),
                _ => None,
            }
        } else {
            match expected {
                Some((ty @ Ty::Struct(made), false)) if is_version(ty) => Some(made),
                _ => None,
            }
        };
        if let Some(made) = made {
            call.made.set(Some(made));
            self.note_fields(call, made, &call.args.iter().collect::<Vec<_>>())?;
            return Ok(true);
        }
        let template = self.structs[index].template.clone().expect("it is one");
        let mut known = vec![None; template.types.len()];
        let mut unclear = Vec::new();
        for (position, (arg, label)) in call.args.iter().zip(&call.labels).enumerate() {
            if !self.note_new(arg, None)? {
                unclear.push(arg);
            }
            let field = match label {
                Some(label) => template.fields.iter().find(|field| field.name.text == label.text),
                None => template.fields.get(position),
            };
            if let Some(field) = field
                && let Some(found) = self.guess(arg)
            {
                // If it cannot be right, that is an error when the value is checked.
                let ty = (&field.ty, field.is_list);
                self.note_types(&template.types, &mut known, ty, found, template.home.file);
            }
        }
        let Some(types) = known.into_iter().collect::<Option<Vec<Ty>>>() else { return Ok(false) };
        let made = self.struct_version(index, types, call.name.span)?;
        call.made.set(Some(made));
        self.note_fields(call, made, &unclear)?;
        Ok(true)
    }

    /// Notes what some of the values for the fields of a new struct create.
    fn note_fields(&mut self, call: &ast::Call, index: usize, args: &[&ast::Expr]) -> Result<()> {
        for (position, (arg, label)) in call.args.iter().zip(&call.labels).enumerate() {
            if !args.iter().any(|other| std::ptr::eq(*other, arg)) {
                continue;
            }
            let fields = &self.structs[index].fields;
            let field = match label {
                Some(label) => fields.iter().find(|field| field.name == label.text),
                None => fields.get(position),
            };
            let expected = field.map(|Field { ty, is_list, .. }| (*ty, *is_list));
            self.note_new(arg, expected)?;
        }
        Ok(())
    }

    /// Notes what the values of a call create, and creates the type that a function for every type returns.
    fn note_function_call(&mut self, call: &ast::Call) -> Result<()> {
        let mut unclear = Vec::new();
        for (position, arg) in call.args.iter().enumerate() {
            let expected = self.taken_at(call, position);
            if !self.note_new(arg, expected)? {
                unclear.push(position);
            }
        }
        if self.is_list_call(call) {
            return Ok(());
        }
        for (function, home) in self.generic_functions(&call.name.text) {
            if function.params.len() < call.args.len() {
                continue;
            }
            let mut known: Known = vec![None; function.types.len()];
            for (param, arg) in function.params.iter().zip(&call.args) {
                if let Some(found) = self.guess(arg) {
                    let ty = (&param.ty, param.is_list);
                    self.note_types(&function.types, &mut known, ty, found, home.file);
                }
            }
            let names: Vec<(String, Ty)> = function
                .types
                .iter()
                .zip(known)
                .filter_map(|(name, ty)| ty.map(|ty| (name.text.clone(), ty)))
                .collect();
            let create = |checker: &mut Self, ty: &TypeName, is_list: bool| {
                let is_known = |name: &ast::Name| {
                    !ty.mentions(&name.text) || names.iter().any(|(other, _)| *other == name.text)
                };
                if !function.types.iter().all(is_known) {
                    return None;
                }
                // An error in it comes when the function is checked.
                let outside = std::mem::replace(&mut checker.home, home);
                let names = std::mem::replace(&mut checker.type_names, names.clone());
                let created = checker.written_type(ty, is_list, call.name.span).ok();
                (checker.home, checker.type_names) = (outside, names);
                created
            };
            for position in &unclear {
                let param = &function.params[*position];
                let expected = create(self, &param.ty, param.is_list);
                self.note_new(&call.args[*position], expected)?;
            }
            if let Some(ty) = &function.returns {
                create(self, ty, function.returns_list);
            }
        }
        Ok(())
    }

    /// What a function takes at this place, if all that the call can mean agree on that.
    fn taken_at(&self, call: &ast::Call, position: usize) -> Expected {
        let name = call.name.text.as_str();
        if self.is_list_call(call) || LIST_FUNCTIONS.iter().any(|(other, _)| *other == name) {
            let takes_item = matches!((name, position), ("add" | "contains" | "index_of", 1) | ("insert", 2));
            let (list, is_list) = self.guess(call.args.first().filter(|_| takes_item)?)?;
            return match self.table_item(list) {
                _ if is_list => Some((list, false)),
                Some(item) => Some((item, false)),
                None => self.grid_item(list).map(|item| (item, true)),
            };
        }
        let mut functions = self.functions.iter().filter(|function| {
            function.name == name
                && !function.in_library
                && !function.is_version
                && self.can_see(function)
                && function.types.len() >= call.args.len()
        });
        let taken = |types: &[Taken]| (types[position].ty, types[position].is_list());
        let first = taken(&functions.next()?.types);
        functions.all(|function| taken(&function.types) == first).then_some(first)
    }

    /// Creates the types of what other sprites declare, as this script can read it.
    pub(super) fn create_sprite_types(&mut self) -> Result<()> {
        let sprites = self.sprites;
        let mut waiting: Vec<&Readable> =
            sprites.known.values().flatten().flat_map(|variables| variables.values()).collect();
        while let Some(readable) = waiting.pop() {
            match readable {
                Readable::Constant(ty, _) => {
                    self.create_shared(ty)?;
                }
                Readable::Struct { ty, fields, .. } => {
                    if let Some(ty) = ty {
                        self.create_shared(ty)?;
                    }
                    waiting.extend(fields.iter().map(|(_, field)| field));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn create_shared(&mut self, ty: &SharedType) -> Result<Ty> {
        Ok(match ty {
            SharedType::Same(ty) => *ty,
            SharedType::Version(template, types) => {
                let types = types.iter().map(|ty| self.create_shared(ty)).collect::<Result<_>>()?;
                Ty::Struct(self.struct_version(*template, types, Span::default())?)
            }
        })
    }

    /// The type here for something that another sprite has.
    pub(super) fn type_of_shared(&self, ty: &SharedType) -> Ty {
        match ty {
            SharedType::Same(ty) => *ty,
            SharedType::Version(template, types) => {
                let types: Vec<Ty> = types.iter().map(|ty| self.type_of_shared(ty)).collect();
                Ty::Struct(self.find_version(*template, &types).expect("`create_sprite_types` created it"))
            }
        }
    }

    /// The type of a variable of another sprite, if this is one.
    pub(super) fn guess_sprite(&self, expr: &ast::Expr) -> Expected {
        let path = expr.path()?;
        let variables = self.sprite_named(&path.name.text)?;
        self.sprite_variable(&path, variables).ok().map(|(_, ty): (Operand, Ty)| (ty, false))
    }

    /// Fails for the name of a template where a type is needed.
    pub(super) fn needs_types<T>(&self, name: &ast::Name, index: usize) -> Result<T> {
        let count = self.structs[index].template.as_ref().map_or(1, |template| template.types.len());
        let message = format!(
            "`{0}` is a struct for every type, so write which ones, as in `{0}<{1}>`",
            name.text,
            vec!["num"; count].join(", ")
        );
        fail(name.span, message)
    }
}

fn no_types_for(name: &str) -> String {
    format!("`{name}` does not take any types, so leave out the `<` and `>` and what is between them")
}

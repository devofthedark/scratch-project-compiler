//! Functions for every type, such as `fn first<T>(T[] list) -> T`.
//!
//! Each call shows what `T` stands for, and there is a version of the function for each type that it is called with. A
//! version is a function like any other, which the script cannot see.

use super::{
    BUILT_IN, Checker, FunctionId, LIST_FUNCTIONS, SHARED_BY_STAGE, Taken, Ty, Type, check_reserved,
};
use crate::diagnostics::{Diagnostic, Result, Span, fail};
use crate::syntax::ast::{self, BinaryOp, ExprKind, Home, TypeName};

/// What goes in front of the types in a message about the code of a version.
const HERE: &str = "; here, ";

/// A function for every type.
pub(super) struct Generic {
    function: ast::Function,
    pub from_stage: bool,
    /// The variables that it can use.
    visible: Vec<usize>,
    /// By the types that it is for.
    versions: Vec<(Vec<Ty>, FunctionId)>,
}

impl Generic {
    pub(super) fn home(&self) -> Home {
        self.function.home
    }
}

/// What the types of a function stand for, as far as that is known.
type Known = Vec<Option<Ty>>;

impl Checker<'_> {
    /// Makes a function for every type known. Its body is only checked for the types that something calls it with.
    pub(super) fn declare_generic(&mut self, function: &ast::Function) -> Result<()> {
        let name = &function.name;
        check_reserved(name, &["__"])?;
        if BUILT_IN.contains(&name.text.as_str()) {
            let message = format!("`{}` is built in, so a function cannot have that name", name.text);
            return fail(name.span, message);
        }
        if self.structs.iter().any(|other| other.name == name.text && other.home.clashes(self.home)) {
            return fail(name.span, format!("there is a struct `{}`{SHARED_BY_STAGE}", name.text));
        }
        if function.stdcall {
            return fail(name.span, "a [stdcall] function cannot be for every type");
        }
        let takes_list = |param: &ast::Param| param.is_list || matches!(param.ty, TypeName::Grid(_));
        if function.params.first().is_some_and(takes_list)
            && LIST_FUNCTIONS.iter().any(|(built_in, _)| *built_in == name.text)
        {
            let message = format!(
                "`{}` is built in for lists, so a function that takes a list first cannot have that name",
                name.text
            );
            return fail(name.span, message);
        }
        for (index, ty) in function.types.iter().enumerate() {
            check_reserved(ty, &["__"])?;
            if function.types[..index].iter().any(|other| other.text == ty.text) {
                return fail(ty.span, format!("`{}` is there already", ty.text));
            }
            if self.find_struct(&ty.text).is_some() || self.find_enum(&ty.text).is_some() {
                let message =
                    format!("there is a type `{0}` already, so `{0}` cannot stand for any type", ty.text);
                return fail(ty.span, message);
            }
            let is_shown = |param: &ast::Param| {
                param.default.is_none() && param.ty.name().is_some_and(|name| name.text == ty.text)
            };
            if !function.params.iter().any(is_shown) {
                let message = format!(
                    "nothing would show what `{0}` is; it has to be the type of a parameter, as in \
                     `fn {1}<{0}>({0}[] list)`",
                    ty.text, name.text
                );
                return fail(ty.span, message);
            }
        }
        let is_same = |other: &&Generic| {
            other.function.name.text == name.text
                && other.from_stage == self.from_stage
                && other.home().clashes(self.home)
                && other.function.params.len() == function.params.len()
        };
        if let Some(other) = self.generics.iter().find(is_same) {
            let message = format!(
                "there is a function `{}` for every type with as many parameters already{}",
                name.text,
                self.other_file_hint(other.home())
            );
            return fail(name.span, message);
        }
        self.create_list_types();
        let (mut function, visible) = (function.clone(), self.visible.clone());
        function.home = self.home;
        self.generics.push(Generic { function, from_stage: self.from_stage, visible, versions: Vec::new() });
        Ok(())
    }

    /// Creates the types of all lists with lists in them. What a call gives is worked out before the call is checked, and
    /// that can be one that nothing else uses.
    fn create_list_types(&mut self) {
        let structs = (0..self.structs.len()).map(Ty::Struct);
        let types = [Type::Num, Type::Str, Type::Bool].map(Ty::One).into_iter();
        let types: Vec<Ty> = types.chain(structs).chain((0..self.enums.len()).map(Ty::Enum)).collect();
        for ty in types.into_iter().filter(|ty| !self.is_list_type(*ty)).collect::<Vec<_>>() {
            if self.has_lists(ty) {
                // It is an error for structs whose lists have lists in them, and nothing can use those lists then.
                let _ = self.list_type(ty, Span { start: 0, end: 0 });
            } else {
                self.grid_type(ty);
            }
        }
    }

    /// The functions with this name for every type. Ones of the script come before the ones of the stage.
    fn generics_named(&self, name: &str) -> Vec<usize> {
        let named = (0..self.generics.len()).filter(|index| {
            let generic = &self.generics[*index];
            // What comes from the stage does not know the ones of a sprite.
            generic.function.name.text == name
                && generic.home().is_for(self.file())
                && !self.in_library
                && (generic.from_stage || !self.from_stage)
        });
        let mut named: Vec<usize> = named.collect();
        named.sort_by_key(|index| {
            let generic = &self.generics[*index];
            (!generic.home().is_private, generic.from_stage)
        });
        named
    }

    pub(super) fn is_generic(&self, name: &str) -> bool {
        !self.generics_named(name).is_empty()
    }

    /// Whether one of them takes a list at this place.
    pub(super) fn takes_any_list(&self, name: &str, index: usize) -> bool {
        self.generics_named(name).into_iter().any(|generic| {
            let param = self.generics[generic].function.params.get(index);
            param.is_some_and(|param| param.is_list || matches!(param.ty, TypeName::Grid(_)))
        })
    }

    /// How the script writes them, as in `first(T[])`.
    pub(super) fn generic_signatures(&self, name: &str) -> Vec<String> {
        let signature = |index: usize| {
            let params = self.generics[index].function.params.iter().map(|param| {
                let ty = match &param.ty {
                    TypeName::Plain(ty) => ty.to_string(),
                    TypeName::Named(name) => name.text.clone(),
                    TypeName::Grid(item) => match &**item {
                        TypeName::Plain(ty) => format!("{ty}[][]"),
                        other => format!("{}[][]", other.name().map_or("", |name| name.text.as_str())),
                    },
                };
                let (reference, list) =
                    (if param.is_ref { "ref " } else { "" }, if param.is_list { "[]" } else { "" });
                format!("{reference}{ty}{list}")
            });
            format!("`{name}({})`", params.collect::<Vec<_>>().join(", "))
        };
        self.generics_named(name).into_iter().map(signature).collect()
    }

    /// The ones that nothing calls.
    pub(super) fn uncalled_generics(&self) -> Vec<(String, Span)> {
        let own = self.generics.iter().filter(|generic| !generic.from_stage && generic.versions.is_empty());
        own.map(|generic| (generic.function.name.text.clone(), generic.function.name.span)).collect()
    }

    /// Notes what a type stands for if a parameter with it gets this. Returns whether that can be right.
    fn note_type(
        &self,
        types: &[ast::Name],
        known: &mut Known,
        param: &ast::Param,
        (ty, is_list): (Ty, bool),
    ) -> bool {
        let position = |name: &ast::Name| types.iter().position(|other| other.text == name.text);
        let Some(index) = param.ty.name().and_then(position) else { return true };
        let found = match (&param.ty, param.is_list) {
            (TypeName::Grid(_), _) => self.grid_item(ty).filter(|_| !is_list),
            (_, true) if is_list => Some(ty),
            (_, true) => self.table_item(ty),
            (_, false) => (!is_list).then_some(ty),
        };
        // A type stands for the items of lists too, and only some lists can be items.
        let found = found.filter(|ty| !self.is_list_type(*ty));
        match (found, known[index]) {
            (Some(found), None) => known[index] = Some(found),
            (Some(found), Some(other)) if found == other => {}
            _ => return false,
        }
        true
    }

    /// The version of a function for every type that fits a call with these types, if that comes before a function that
    /// is only for these.
    pub(super) fn generic_version(
        &mut self,
        name: &str,
        args: &[Taken],
        call: Span,
        comes_first: impl Fn(&Generic) -> bool,
    ) -> Result<Option<FunctionId>> {
        for index in self.generics_named(name) {
            let Generic { function, .. } = &self.generics[index];
            let params = &function.params;
            if !comes_first(&self.generics[index])
                || params.len() < args.len()
                || params[args.len()..].iter().any(|param| param.default.is_none())
            {
                continue;
            }
            let mut known = vec![None; function.types.len()];
            let note = |(param, arg): (&ast::Param, &Taken)| {
                self.note_type(&function.types, &mut known, param, (arg.ty, arg.is_list()))
            };
            if !params.iter().zip(args).all(note) {
                continue;
            }
            // Every type is the one of a parameter that calls cannot leave out.
            let types: Vec<Ty> = known.into_iter().map(|ty| ty.expect("a value shows it")).collect();
            if let Some((_, id)) = self.generics[index].versions.iter().find(|(other, _)| *other == types) {
                if self.fits(*id, args) {
                    return Ok(Some(*id));
                }
                continue;
            }
            let caller_from_stage = self.from_stage;
            let made = self.make_version(index, &types, args);
            match made.map_err(|error| self.in_version(error, index, &types, call, caller_from_stage))? {
                Some(id) => return Ok(Some(id)),
                None => continue,
            }
        }
        Ok(None)
    }

    fn fits(&self, id: FunctionId, args: &[Taken]) -> bool {
        self.functions[id.0].types.iter().zip(args).all(|(taken, arg)| taken.fits(*arg))
    }

    /// Checks the function for these types. Returns nothing if the rest of its parameters do not fit.
    fn make_version(&mut self, index: usize, types: &[Ty], args: &[Taken]) -> Result<Option<FunctionId>> {
        let Generic { function, from_stage, visible, .. } = &self.generics[index];
        let (function, from_stage, visible) = (function.clone(), *from_stage, visible.clone());
        let names = function.types.iter().map(|name| name.text.clone()).zip(types.iter().copied()).collect();
        let sent = self.sent.len();
        let home = std::mem::replace(&mut self.home, function.home);
        let made = self.apart(names, visible, (false, from_stage), |checker| {
            for (param, arg) in function.params.iter().zip(args) {
                let (ty, is_list) = checker.written_type(&param.ty, param.is_list, param.name.span)?;
                if (ty, is_list) != (arg.ty, arg.is_list()) {
                    return Ok(None);
                }
            }
            let id = checker.declare_function(&function)?;
            checker.functions[id.0].is_version = true;
            // Before its body, which can call it again.
            checker.generics[index].versions.push((types.to_vec(), id));
            checker.body(&function, id)?;
            Ok(Some(id))
        });
        self.home = home;
        self.sent[sent..].iter_mut().for_each(|message| message.from_stage |= from_stage);
        made
    }

    /// Checks something in the middle of something else, without changing what that is about. `from` says whether this is
    /// in the library, and whether it is from the stage.
    pub(super) fn apart<R>(
        &mut self,
        types: Vec<(String, Ty)>,
        visible: Vec<usize>,
        from: (bool, bool),
        check: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let types = std::mem::replace(&mut self.type_names, types);
        let visible = std::mem::replace(&mut self.visible, visible);
        let current = self.current.take();
        let event = self.event.take();
        let calls = std::mem::take(&mut self.calls);
        let before = std::mem::take(&mut self.before);
        let temporaries = std::mem::take(&mut self.temporaries);
        let copied = std::mem::take(&mut self.copied_items);
        let changed = std::mem::take(&mut self.changed_items);
        let statement_call = self.statement_call.take();
        let loops = std::mem::take(&mut self.loops);
        let is_in_advance = std::mem::take(&mut self.is_in_advance);
        let needs_refresh = self.needs_refresh.take();
        let pauses = self.pauses;
        let outside = (self.in_library, self.from_stage);
        (self.in_library, self.from_stage) = from;
        let result = check(self);
        (self.in_library, self.from_stage) = outside;
        (self.type_names, self.visible) = (types, visible);
        (self.current, self.event, self.calls) = (current, event, calls);
        (self.before, self.temporaries) = (before, temporaries);
        (self.copied_items, self.changed_items, self.statement_call) = (copied, changed, statement_call);
        (self.needs_refresh, self.pauses, self.loops) = (needs_refresh, pauses, loops);
        self.is_in_advance = is_in_advance;
        result
    }

    /// An error in a version, which says what the types are.
    fn in_version(
        &self,
        mut error: Diagnostic,
        index: usize,
        types: &[Ty],
        call: Span,
        caller_from_stage: bool,
    ) -> Diagnostic {
        let Generic { function, from_stage, .. } = &self.generics[index];
        if !error.message.contains(HERE) {
            let types = function.types.iter().zip(types);
            let types: Vec<String> =
                types.map(|(name, ty)| format!("`{}` is `{}`", name.text, self.type_name(*ty))).collect();
            error.message += &format!("{HERE}{}", types.join(" and "));
        }
        if *from_stage && !caller_from_stage {
            // The code is in another file.
            let name = &function.name.text;
            error = Diagnostic {
                span: call,
                message: format!("`{name}` in the stage's script does not work with this: {}", error.message),
            };
        }
        error
    }

    /// The type that a call to one of them returns, and whether it is a list of these, without checking the call.
    pub(super) fn generic_shape(&self, call: &ast::Call) -> Option<(Ty, bool)> {
        self.generics_named(&call.name.text).into_iter().find_map(|index| {
            let function = &self.generics[index].function;
            if function.params.len() < call.args.len() {
                return None;
            }
            let mut known = vec![None; function.types.len()];
            for (param, arg) in function.params.iter().zip(&call.args) {
                if let Some(found) = self.guess(arg)
                    && !self.note_type(&function.types, &mut known, param, found)
                {
                    return None;
                }
            }
            let returns = function.returns.as_ref()?;
            let name = returns.name();
            let stands_for = name.and_then(|name| function.types.iter().position(|ty| ty.text == name.text));
            let item = match (stands_for, name) {
                (Some(index), _) => known[index]?,
                (None, Some(name)) => match self.find_struct_for(function.home.file, &name.text) {
                    Some(index) => Ty::Struct(index),
                    None => Ty::Enum(self.find_enum_for(function.home.file, &name.text)?),
                },
                (None, None) => match returns {
                    TypeName::Plain(ty) => Ty::One(*ty),
                    TypeName::Grid(item) => match &**item {
                        TypeName::Plain(ty) => Ty::One(*ty),
                        _ => return None,
                    },
                    TypeName::Named(_) => return None,
                },
            };
            let list_of = |is_right: &dyn Fn(&super::Struct) -> bool| {
                self.structs.iter().position(is_right).map(|index| (Ty::Struct(index), false))
            };
            match item {
                _ if matches!(returns, TypeName::Grid(_)) => list_of(&|other| other.grid == Some(item)),
                Ty::Struct(index) if function.returns_list && self.has_lists(item) => {
                    list_of(&|other| other.table == Some(index))
                }
                _ => Some((item, function.returns_list)),
            }
        })
    }

    /// The type that a value seems to have, and whether it is a list of these.
    pub(super) fn guess(&self, expr: &ast::Expr) -> Option<(Ty, bool)> {
        let one = |ty| Some((Ty::One(ty), false));
        match &expr.kind {
            ExprKind::Number { .. } | ExprKind::Negate(_) => one(Type::Num),
            ExprKind::Text(_) => one(Type::Str),
            ExprKind::Bool(_) | ExprKind::Not(_) => one(Type::Bool),
            ExprKind::Binary { op: BinaryOp::Add, left, right } => {
                let is_text = |side| self.guess(side) == one(Type::Str);
                one(if is_text(left) || is_text(right) { Type::Str } else { Type::Num })
            }
            ExprKind::Binary { op, .. } => one(match op {
                BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => Type::Num,
                _ => Type::Bool,
            }),
            ExprKind::List(items) => {
                let (item, is_list) = items.iter().find_map(|item| self.guess(item))?;
                let whole = |is_right: &dyn Fn(&super::Struct) -> bool| {
                    self.structs.iter().position(is_right).map(|index| (Ty::Struct(index), false))
                };
                match item {
                    _ if is_list => whole(&|other| other.grid == Some(item)),
                    Ty::Struct(index) if self.has_lists(item) => whole(&|other| other.table == Some(index)),
                    _ => Some((item, true)),
                }
            }
            ExprKind::Field { object, field } => self.shape(expr).or_else(|| {
                let ExprKind::Variable(name) = &object.kind else { return None };
                let index = self.enum_type(name)?;
                self.enums[index].values.contains(&field.text).then_some((Ty::Enum(index), false))
            }),
            ExprKind::Item { list, .. } => self
                .shape(expr)
                .or_else(|| if self.guess(list) == one(Type::Str) { one(Type::Str) } else { None }),
            ExprKind::Call(call) => match call.name.text.as_str() {
                "num" | "length" | "index_of" => one(Type::Num),
                "str" => one(Type::Str),
                "contains" => one(Type::Bool),
                _ => self.shape(expr),
            },
            ExprKind::Choose { yes, no, .. } => self.guess(yes).or_else(|| self.guess(no)),
            ExprKind::Switch { cases, otherwise, .. } => {
                let mut values = cases.iter().map(|case| &case.value).chain(otherwise.as_deref());
                values.find_map(|value| self.guess(value))
            }
            ExprKind::Default(value, _) => self.guess(value),
            ExprKind::Nothing => None,
            ExprKind::Variable(_) => self.shape(expr),
        }
    }
}

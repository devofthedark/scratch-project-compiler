//! Which names a file can use. Everything outside every function and `on` block belongs to one file, and what is
//! `private` only exists there. In that file, it hides what other files call the same.

use super::{Binding, Checker, Scope, SharedItem};
use crate::diagnostics::{Result, fail};
use crate::syntax::ast::{self, File, Home, Item, Name, StmtKind};

/// What a name can stand for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Variable,
    Constant,
    Function,
    Struct,
    Enum,
}

impl Kind {
    /// What hides something of this kind with the same name if it is private.
    fn hidden_by(self) -> &'static [Kind] {
        match self {
            Kind::Variable | Kind::Constant => &[Kind::Variable, Kind::Constant, Kind::Enum],
            // Functions can have the same name if they take different values.
            Kind::Function => &[Kind::Struct],
            Kind::Struct => &[Kind::Struct, Kind::Enum, Kind::Function],
            Kind::Enum => &[Kind::Struct, Kind::Enum],
        }
    }
}

/// Something that is declared outside every function and `on` block, maybe further down.
#[derive(Debug)]
pub(super) struct Declaration<'a> {
    pub name: String,
    pub kind: Kind,
    home: Home,
    pub structure: Option<&'a ast::Struct>,
    function: Option<&'a ast::Function>,
}

impl Declaration<'_> {
    /// Whether this is a variable that every file can use. In Scratch, these always have the name from the script.
    pub fn is_shared_variable(&self) -> bool {
        matches!(self.kind, Kind::Variable | Kind::Constant) && !self.home.is_private
    }
}

/// What the script itself declares.
pub(super) fn own(item: &Item) -> Option<Declaration<'_>> {
    let (name, kind, home) = match item {
        Item::Function(function) => (&function.name, Kind::Function, function.home),
        Item::Struct(structure) => (&structure.name, Kind::Struct, structure.home),
        Item::Enum(enumeration) => (&enumeration.name, Kind::Enum, enumeration.home),
        Item::Statement(statement, home) => match &statement.kind {
            StmtKind::Declare { name, .. } => (name, Kind::Variable, *home),
            StmtKind::Constant { name, .. } => (name, Kind::Constant, *home),
            _ => return None,
        },
        Item::Event(_) | Item::Import(_) => return None,
    };
    let structure = if let Item::Struct(structure) = item { Some(structure) } else { None };
    let function = if let Item::Function(function) = item { Some(function) } else { None };
    Some(Declaration { name: name.text.clone(), kind, home, structure, function })
}

/// What only one file of the stage can use. The functions of that file are checked again for sprites.
pub(super) fn private_of_stage(stage: &super::Shared) -> Vec<Declaration<'static>> {
    let items = stage.items.iter().map(|item| match item {
        SharedItem::Variable(variable) => {
            let kind = if variable.is_constant { Kind::Constant } else { Kind::Variable };
            (&variable.name, kind, variable.home)
        }
        SharedItem::Constant(name, _, _, home) => (name, Kind::Constant, *home),
        SharedItem::Function(function) => (&function.name.text, Kind::Function, function.home),
    });
    let structs = stage.structs.iter().map(|structure| (&structure.name, Kind::Struct, structure.home));
    let enums = stage.enums.iter().map(|enumeration| (&enumeration.name, Kind::Enum, enumeration.home));
    let private = items.chain(structs).chain(enums).filter(|(_, _, home)| home.is_private);
    private
        .map(|(name, kind, home)| Declaration {
            name: name.clone(),
            kind,
            home: home.of_stage(),
            structure: None,
            function: None,
        })
        .collect()
}

impl<'a> Checker<'a> {
    /// The file with the code that is being checked.
    pub(super) fn file(&self) -> File {
        self.home.file
    }

    /// Checks something that was written in this file, in the middle of something else.
    pub(super) fn in_file<T>(&mut self, file: File, check: impl FnOnce(&mut Self) -> T) -> T {
        let home = std::mem::replace(&mut self.home, Home { file, is_private: false });
        let result = check(self);
        self.home = home;
        result
    }

    fn named(&self, name: &str) -> impl Iterator<Item = &Declaration<'a>> {
        self.declared.get(name).into_iter().flatten()
    }

    /// Whether this file has something private with this name, so that it does not see a `kind` of other files.
    fn hides(&self, file: File, name: &str, kind: Kind) -> bool {
        self.named(name).any(|other| {
            other.home.is_private && other.home.file == file && kind.hidden_by().contains(&other.kind)
        })
    }

    pub(super) fn has_private(&self, name: &str, kind: Kind) -> bool {
        self.named(name)
            .any(|other| other.home.is_private && other.home.file == self.file() && other.kind == kind)
    }

    /// What a file means with this name, if the script declares it anywhere.
    pub(super) fn declaration_for(&self, file: File, name: &str, kind: Kind) -> Option<&Declaration<'a>> {
        let mut found = self.named(name).filter(|other| other.kind == kind && other.home.is_for(file));
        let first = found.next()?;
        if first.home.is_private {
            return Some(first);
        }
        match found.find(|other| other.home.is_private) {
            None if self.hides(file, name, kind) => None,
            private => private.or(Some(first)),
        }
    }

    pub(super) fn declares(&self, name: &str, kind: Kind) -> bool {
        self.declaration_for(self.file(), name, kind).is_some()
    }

    /// Whether the current file can use a function of the script with this name that takes this many values.
    pub(super) fn declares_function(&self, name: &str, count: usize) -> bool {
        let functions = self.named(name).filter(|other| other.home.is_for(self.file()));
        functions.filter_map(|other| other.function).any(|function| takes(function, count))
    }

    /// Whether another declaration of the script with this name and kind cannot be there together with the current one.
    pub(super) fn clashes(&self, name: &str, kind: Kind) -> bool {
        self.named(name).any(|other| other.kind == kind && other.home.clashes(self.home))
    }

    /// Whether only other files can use what has this name.
    pub(super) fn is_private_elsewhere(&self, name: &str, kinds: &[Kind]) -> bool {
        self.named(name).any(|other| kinds.contains(&other.kind) && !other.home.is_for(self.file()))
    }

    /// Picks what a file means from everything with this name: its own private one, or else the one for all files.
    fn pick(
        &self,
        file: File,
        name: &str,
        kind: Kind,
        found: impl Iterator<Item = (usize, Home)>,
    ) -> Option<usize> {
        let usable: Vec<_> = found.filter(|(_, home)| home.is_for(file)).collect();
        if let Some((index, _)) = usable.iter().find(|(_, home)| home.is_private) {
            return Some(*index);
        }
        usable.first().filter(|_| !self.hides(file, name, kind)).map(|(index, _)| *index)
    }

    pub(super) fn find_enum_for(&self, file: File, name: &str) -> Option<usize> {
        let named = self.enums.iter().enumerate().filter(|(_, other)| other.name == name);
        self.pick(file, name, Kind::Enum, named.map(|(index, other)| (index, other.home)))
    }

    pub(super) fn find_struct_for(&self, file: File, name: &str) -> Option<usize> {
        let named = self.structs.iter().enumerate().filter(|(_, other)| other.name == name);
        self.pick(file, name, Kind::Struct, named.map(|(index, other)| (index, other.home)))
    }

    pub(super) fn find_enum(&self, name: &str) -> Option<usize> {
        self.find_enum_for(self.file(), name)
    }

    pub(super) fn find_struct(&self, name: &str) -> Option<usize> {
        self.find_struct_for(self.file(), name)
    }

    pub(super) fn find_variable(&self, name: &str) -> Option<&Binding> {
        let visible = self.visible.iter().rev().map(|index| &self.bindings[*index]);
        let mut found = visible
            .filter(|other| other.name == name && other.home.is_none_or(|home| home.is_for(self.file())));
        let first = found.next()?;
        if first.home.is_none_or(|home| home.is_private) {
            return Some(first);
        }
        // Behind this one, there are only others outside every function and `on` block.
        match found.find(|other| other.home.is_some_and(|home| home.is_private)) {
            None if self.hides(self.file(), name, Kind::Variable) => None,
            private => private.or(Some(first)),
        }
    }

    /// Fails if there is another variable that some file could not tell apart from this one, which is outside every
    /// function and `on` block.
    pub(super) fn check_top_level_name(&self, name: &Name) -> Result<()> {
        let visible = self.visible.iter().rev().map(|index| &self.bindings[*index]);
        let mut others = visible.filter(|other| other.name == name.text);
        let is_same = |other: &&Binding| other.home.is_none_or(|home| home.clashes(self.home));
        let Some(Binding { scope, home, .. }) = others.find(is_same) else { return Ok(()) };
        let hint = match home {
            _ if *scope == Scope::Stage => super::SHARED_BY_STAGE,
            Some(home) => self.other_file_hint(*home),
            None => "",
        };
        fail(name.span, format!("variable `{}` already exists{hint}", name.text))
    }

    /// What to do about something with the same name that has this home, to go at the end of an error message.
    pub(super) fn other_file_hint(&self, other: Home) -> &'static str {
        if other.file == self.file() {
            return "";
        }
        " in another file; write `private` in front of one of them, so that only its own file can use it"
    }

    /// The name in Scratch of a variable outside every function and `on` block. The editor cannot have two with the same
    /// one, so private ones get a number if their name is taken. Sprites find the variables of the stage by this name.
    pub(super) fn name_in_scratch(&mut self, name: &str) -> String {
        if !self.home.is_private {
            return name.into();
        }
        let numbered = (2..).map(|number| format!("{name} {number}"));
        let mut names = std::iter::once(name.to_owned()).chain(numbered);
        let free = names.find(|name| !self.top_level_names.contains(name)).expect("the numbers go on");
        self.top_level_names.insert(free.clone());
        free
    }
}

/// The error for something that only another file can use.
pub(super) fn only_elsewhere(name: &str) -> String {
    format!("`{name}` is `private`, so only the file that declares it can use it")
}

/// Whether a function takes this many values.
fn takes(function: &ast::Function, count: usize) -> bool {
    let needed = function.params.iter().filter(|param| param.default.is_none()).count();
    (needed..=function.params.len()).contains(&count)
}

//! Finds the files that a script imports, and shows problems in the right one.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::diagnostics::{Diagnostic, Span, fail};
use crate::project::SCRIPT_FILE;
use crate::syntax::ast::{Item, Name, StmtKind};
use crate::syntax::lexer::{decode, tokenize};
use crate::syntax::parser::parse_from;
use crate::syntax::token::TokenKind;

/// A script with everything that it imports.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub items: Vec<Item>,
    pub files: Files,
    /// Which files these are, however their paths are written.
    known: BTreeSet<PathBuf>,
}

/// The files of a script. Places in all of them count on from one file to the next, so that each one is only in one.
#[derive(Debug, Clone, Default)]
pub struct Files(Vec<File>);

#[derive(Debug, Clone)]
struct File {
    /// Where its places start.
    start: usize,
    shown_path: String,
    source: String,
}

impl Files {
    /// A script that is a single file.
    pub fn single(shown_path: &str, source: &str) -> Self {
        let mut files = Files::default();
        files.add(shown_path.into(), source.into());
        files
    }

    fn add(&mut self, shown_path: String, source: String) -> usize {
        // The end of one file is another place than the start of the next.
        let start = self.0.last().map_or(0, |file| file.start + file.source.len() + 1);
        self.0.push(File { start, shown_path, source });
        start
    }

    /// The path of the script itself.
    pub fn script(&self) -> &str {
        &self.0[0].shown_path
    }

    pub fn is_imported(&self, span: Span) -> bool {
        self.0.get(1).is_some_and(|file| span.start >= file.start)
    }

    pub fn sources(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|file| file.source.as_str())
    }

    fn find(&self, span: Span) -> (&File, Span) {
        let file = self.0.iter().rfind(|file| file.start <= span.start).expect("the first one starts at 0");
        (file, Span { start: span.start - file.start, end: span.end - file.start })
    }

    /// The problem with its place in the right file.
    pub fn render(&self, problem: &Diagnostic) -> String {
        let (file, span) = self.find(problem.span);
        Diagnostic { span, message: problem.message.clone() }.render(&file.shown_path, &file.source)
    }

    /// What the script says at a place, on a single line.
    pub fn text(&self, span: Span) -> String {
        let (file, span) = self.find(span);
        file.source[span.start..span.end].split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The path and line of a place.
    pub fn line(&self, span: Span) -> String {
        let (file, span) = self.find(span);
        let line = Diagnostic { span, message: String::new() }.position(&file.source).0;
        format!("{}:{line}", file.shown_path)
    }
}

/// Reads the script in this folder of the project, and what it imports. `shown_path` is its path in the project. A
/// sprite can use what the stage imports, so it does not get that again.
pub fn load(dir: &Path, shown_path: &str, stage: Option<&Loaded>) -> Result<Loaded, String> {
    let path = dir.join(shown_path);
    let source = fs::read(&path).map_err(|e| format!("cannot read {shown_path}: {e}"))?;
    let scripts = [dir.join(SCRIPT_FILE), path.clone()].map(|path| identity(&path));
    let mut loader = Loader {
        dir,
        scripts,
        loaded: Loaded { items: Vec::new(), files: Files::default(), known: BTreeSet::new() },
        stage,
    };
    match loader.file(Path::new(shown_path), decode(&source), true) {
        Ok(()) => Ok(loader.loaded),
        Err(problem) => Err(loader.loaded.files.render(&problem)),
    }
}

/// These scripts and everything that they import, also what does not exist. Finds what it can if there are errors. All
/// paths start at the project's folder.
pub fn reachable(dir: &Path, scripts: Vec<PathBuf>) -> BTreeSet<PathBuf> {
    let mut found = BTreeSet::new();
    let mut waiting = scripts;
    while let Some(path) = waiting.pop() {
        if !found.insert(path.clone()) {
            continue;
        }
        let Ok(source) = fs::read(dir.join(&path)) else { continue };
        let Ok(tokens) = tokenize(&decode(&source)) else { continue };
        for pair in tokens.windows(2) {
            if let (TokenKind::Identifier(word), TokenKind::Text(text)) = (&pair[0].kind, &pair[1].kind)
                && word == "import"
            {
                waiting.push(join_from(&path, text));
            }
        }
    }
    found
}

/// The same for every way to write the path of a file that exists.
fn identity(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

struct Loader<'a> {
    dir: &'a Path,
    /// The scripts of the stage and of this target.
    scripts: [PathBuf; 2],
    loaded: Loaded,
    stage: Option<&'a Loaded>,
}

impl Loader<'_> {
    /// `path` starts at the project's folder.
    fn file(&mut self, path: &Path, source: String, is_script: bool) -> Result<(), Diagnostic> {
        let start = self.loaded.files.add(shown(path), source.clone());
        for item in parse_from(&source, start)? {
            match item {
                Item::Import(name) => self.import(path, &name)?,
                item if is_script => self.loaded.items.push(item),
                item => {
                    check_can_import(&item)?;
                    self.loaded.items.push(item);
                }
            }
        }
        Ok(())
    }

    /// `importer` is the file that imports the one with this name.
    fn import(&mut self, importer: &Path, name: &Name) -> Result<(), Diagnostic> {
        let text = name.text.as_str();
        if text.contains('\\') {
            let message =
                format!("write `/` between folders, as in `import \"{}\";`", text.replace('\\', "/"));
            return fail(name.span, message);
        }
        if text.is_empty() || Path::new(text).is_absolute() {
            let message =
                "write the path of a file from the folder of this one, as in `import \"shared.spc\";`";
            return fail(name.span, message);
        }
        let path = join_from(importer, text);
        let full = self.dir.join(&path);
        if !full.is_file() {
            let hint = self.other_path(importer, text).map_or(String::new(), |other| {
                format!("; to import `{}`, write `import \"{other}\";`", shown(&join_from(importer, &other)))
            });
            let what = if full.is_dir() { "is a folder, and not a file" } else { "does not exist" };
            return fail(name.span, format!("`{}` {what}{hint}", shown(&path)));
        }
        let id = identity(&full);
        if self.scripts.contains(&id) {
            let message = if id == self.scripts[0] && self.stage.is_some() {
                "sprites can use what the stage's script declares without importing it"
            } else {
                "a script cannot be imported by itself, or by what it imports"
            };
            return fail(name.span, message);
        }
        if self.stage.is_some_and(|stage| stage.known.contains(&id)) || !self.loaded.known.insert(id) {
            return Ok(());
        }
        let source = match fs::read(&full) {
            Ok(source) => decode(&source),
            Err(e) => return fail(name.span, format!("cannot read `{}`: {e}", shown(&path))),
        };
        self.file(&path, source, false)
    }

    /// Another way to write a path that does not lead to a file, if that one does.
    fn other_path(&self, importer: &Path, text: &str) -> Option<String> {
        let folders = importer.parent().map_or(0, |folder| {
            folder.components().filter(|component| matches!(component, Component::Normal(_))).count()
        });
        // Without the ending, or from the folder of the project.
        let from_project = format!("{}{text}", "../".repeat(folders));
        [format!("{text}.spc"), format!("{from_project}.spc"), from_project]
            .into_iter()
            .find(|other| self.dir.join(join_from(importer, other)).is_file())
    }
}

/// Only scripts can have code that runs by itself.
fn check_can_import(item: &Item) -> Result<(), Diagnostic> {
    match item {
        Item::Event(event) => fail(
            event.name.span,
            "a file that is imported cannot have `on` blocks; put a function here, and call it from the script",
        ),
        Item::Statement(statement, _)
            if !matches!(statement.kind, StmtKind::Declare { .. } | StmtKind::Constant { .. }) =>
        {
            fail(statement.span, "this has to go inside a function, which the script can call")
        }
        _ => Ok(()),
    }
}

fn join_from(importer: &Path, text: &str) -> PathBuf {
    join(importer.parent().unwrap_or(Path::new("")), text)
}

/// The path without `.`, and with `..` only at the start.
fn join(folder: &Path, text: &str) -> PathBuf {
    let mut joined = PathBuf::new();
    for component in folder.join(text).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if matches!(joined.components().next_back(), Some(Component::Normal(_))) => {
                joined.pop();
            }
            component => joined.push(component),
        }
    }
    joined
}

/// With `/` on every system, as scripts write it.
pub fn shown(path: &Path) -> String {
    let parts: Vec<_> = path.components().map(|component| component.as_os_str().to_string_lossy()).collect();
    parts.join("/")
}

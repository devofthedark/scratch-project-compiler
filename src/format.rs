//! `spc format`: tidies up the spaces and lines of scripts. It only changes what is between the tokens, and keeps the
//! line breaks inside a statement, and blocks that are on a single line.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostics::{Diagnostic, Span};
use crate::imports;
use crate::project::config::{self, ProjectConfig};
use crate::project::scaffold::write_atomic;
use crate::project::{CONFIG_FILE, SCRIPT_FILE, is_own_folder, require_project};
use crate::syntax::lexer::tokenize;
use crate::syntax::parser::{Layout, parse_with_layout};
use crate::syntax::token::{Token, TokenKind};

const INDENT: usize = 4;

/// Formats the scripts of a project, and the files that they import from its folder. Returns the paths of the ones that
/// were not tidy. If one has an error, all of them stay as they are.
pub fn format_project(dir: &Path, writes: bool) -> Result<Vec<String>, String> {
    require_project(dir)?;
    let project: ProjectConfig = config::read(&dir.join(CONFIG_FILE))?;
    let sprites = project.sprites.iter().filter(|name| is_own_folder(name));
    let scripts: Vec<PathBuf> = std::iter::once(PathBuf::from(SCRIPT_FILE))
        .chain(sprites.map(|name| Path::new(name).join(SCRIPT_FILE)))
        .collect();
    let mut paths = scripts.clone();
    let imported = imports::reachable(dir, scripts.clone());
    // `spc check` finds the ones that do not exist.
    paths.extend(imported.into_iter().filter(|path| !scripts.contains(path) && dir.join(path).is_file()));

    let folder = fs::canonicalize(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let (mut seen, mut changed) = (BTreeSet::new(), Vec::new());
    for path in paths {
        let (full, shown) = (dir.join(&path), imports::shown(&path));
        let problem = |e: std::io::Error| format!("cannot read {shown}: {e}");
        let real = fs::canonicalize(&full).map_err(problem)?;
        // Another project may need the ones outside as they are.
        if !real.starts_with(&folder) || !seen.insert(real) {
            continue;
        }
        let source = String::from_utf8(fs::read(&full).map_err(problem)?)
            .map_err(|_| format!("cannot format {shown}: save the file as UTF-8 first"))?;
        let formatted = format(&source).map_err(|e| e.render(&shown, &source))?;
        if formatted != source {
            changed.push((full, shown, formatted));
        }
    }
    if writes {
        for (full, _, formatted) in &changed {
            write_atomic(full, formatted.as_bytes())?;
        }
    }
    Ok(changed.into_iter().map(|(_, shown, _)| shown).collect())
}

/// The same script in a tidy form.
pub fn format(source: &str) -> Result<String, Diagnostic> {
    let (_, layout) = parse_with_layout(source, 0)?;
    let tokens = tokenize(source)?;
    let mut text = Formatter::new(source, &tokens, &layout).run();
    if source.find('\n').is_some_and(|end| source[..end].ends_with('\r')) {
        text = text.replace('\n', "\r\n");
    }
    if source.starts_with('\u{feff}') {
        text.insert(0, '\u{feff}');
    }
    // Someone's work is at stake, so this does not rely on everything above being right.
    if parse_with_layout(&text, 0).is_err() || contents(&text) != contents(source) {
        let span = Span { start: 0, end: 0 };
        let message = "this script cannot be formatted, which is a mistake in `spc`; it stays as it is";
        return Err(Diagnostic { span, message: message.into() });
    }
    Ok(text)
}

/// The tokens and comments of a script, without the spaces around them.
fn contents(source: &str) -> Option<Vec<String>> {
    let tokens = tokenize(source).ok()?;
    let mut contents = Vec::new();
    let mut end = 0;
    for token in &tokens {
        for comment in comments(&source[end..token.span.start]).0 {
            contents.push(comment.text.lines().map(str::trim).collect::<Vec<_>>().join("\n"));
        }
        contents.push(source[token.span.start..token.span.end].to_owned());
        end = token.span.end;
    }
    Some(contents)
}

struct Comment<'a> {
    text: &'a str,
    /// How many line breaks are in front of it.
    breaks: usize,
    /// Where it starts, from the start of what it was found in.
    start: usize,
}

impl Comment<'_> {
    fn ends_line(&self) -> bool {
        self.text.starts_with("//")
    }
}

/// The comments between two tokens, and how many line breaks come after the last one.
fn comments(gap: &str) -> (Vec<Comment<'_>>, usize) {
    let mut comments = Vec::new();
    let mut end = 0;
    loop {
        let Some(start) = gap[end..].find('/').map(|start| end + start) else {
            return (comments, gap[end..].matches('\n').count());
        };
        let breaks = gap[end..start].matches('\n').count();
        let rest = &gap[start..];
        let length = if let Some(text) = rest.strip_prefix("/*") {
            text.find("*/").map_or(rest.len(), |length| length + 4)
        } else {
            rest.find(['\n', '\r']).unwrap_or(rest.len())
        };
        end = start + length;
        comments.push(Comment { text: &rest[..length], breaks, start });
    }
}

/// Brackets that are open. The first level is the file itself.
struct Level {
    /// Whether these are `{ }`.
    is_block: bool,
    /// Whether what is in here is separated by commas, and not one statement after the other.
    is_list: bool,
    /// Whether the `{` and `}` are on different lines.
    is_long: bool,
    /// How far the line with the closing bracket is indented, and the lines before it.
    outside: usize,
    inside: usize,
    /// The same for the line where the current statement or item starts.
    current: usize,
    /// The same for the line of a `switch` that gives a value, until its `{`.
    switch: Option<usize>,
}

struct Formatter<'a> {
    source: &'a str,
    tokens: &'a [Token],
    layout: &'a Layout,
    text: String,
    levels: Vec<Level>,
    /// How far the last line is indented.
    line: usize,
    /// Whether the last `}` belongs to a block with several lines.
    was_long: bool,
}

impl<'a> Formatter<'a> {
    fn new(source: &'a str, tokens: &'a [Token], layout: &'a Layout) -> Self {
        let file = Level {
            is_block: true,
            is_list: false,
            is_long: true,
            outside: 0,
            inside: 0,
            current: 0,
            switch: None,
        };
        Formatter {
            source,
            tokens,
            layout,
            text: String::new(),
            levels: vec![file],
            line: 0,
            was_long: false,
        }
    }

    fn run(mut self) -> String {
        for index in 0..self.tokens.len() {
            self.token(index);
        }
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text
    }

    fn level(&mut self) -> &mut Level {
        self.levels.last_mut().expect("the file is always there")
    }

    fn is(&self, index: usize, symbols: &[&str]) -> bool {
        matches!(self.tokens[index].kind, TokenKind::Symbol(symbol) if symbols.contains(&symbol))
    }

    fn is_in(&self, index: usize, places: &BTreeSet<usize>) -> bool {
        places.contains(&self.tokens[index].span.start)
    }

    /// Writes a token with the comments in front of it.
    fn token(&mut self, index: usize) {
        let Span { start, end } = self.tokens[index].span;
        let gap_start = index.checked_sub(1).map_or(0, |previous| self.tokens[previous].span.end);
        let (comments, breaks) = comments(&self.source[gap_start..start]);
        let is_end = self.tokens[index].kind == TokenKind::EndOfFile;
        let is_closing = self.is(index, &[")", "]", "}"]);

        let starts = self.starts(index);
        let (outside, inside, current) = {
            let level = self.level();
            (level.outside, level.inside, level.current)
        };
        let indent = if starts || is_end {
            inside
        } else if index > 0 && self.belongs_to_start(index) {
            current
        } else {
            current + 1
        };
        let mut after_line_comment = false;
        for (number, comment) in comments.iter().enumerate() {
            let mut breaks = comment.breaks.min(2).max(usize::from(after_line_comment));
            if number == 0 && index > 0 && self.is(index - 1, &["(", "[", "{"]) {
                breaks = breaks.min(1);
            }
            let indent = if is_closing { inside } else { indent };
            let is_first = self.text.is_empty();
            if !self.new_line(breaks, indent) && !is_first && !self.text.ends_with(['(', '[']) {
                self.text.push(' ');
            }
            self.comment(comment, gap_start, breaks > 0 || is_first);
            after_line_comment = comment.ends_line();
        }
        if is_end {
            return;
        }

        let breaks = if after_line_comment {
            breaks.clamp(1, 2)
        } else {
            // A comment that starts a line can have what it is about behind it.
            let has_own_line = comments.first().is_some_and(|comment| comment.breaks > 0 || index == 0);
            match breaks {
                0 if has_own_line && !self.is(index, &["}"]) => 0,
                _ => self.breaks(index, breaks.min(2), !comments.is_empty(), starts),
            }
        };
        let breaks = if is_closing { breaks.min(1) } else { breaks };
        let is_new = self.new_line(breaks, if is_closing { outside } else { indent });
        if !is_new && index > 0 && self.has_space(index, !comments.is_empty()) {
            self.text.push(' ');
        }
        if starts {
            self.level().current = self.line;
        }
        self.text += &self.source[start..end];
        self.change_level(index);
    }

    /// Whether this token starts a statement, or an item between commas.
    fn starts(&self, index: usize) -> bool {
        let level = self.levels.last().expect("the file is always there");
        let is_first = index == 0 || self.is(index - 1, &["(", "[", "{"]);
        is_first
            || self.is_in(index, &self.layout.starts)
            || self.is(index - 1, &[","]) && level.is_list
            || self.is(index - 1, &[";"]) && !level.is_block
    }

    /// Whether this token is as far to the left as the statement that it belongs to, if it is on a line of its own.
    fn belongs_to_start(&self, index: usize) -> bool {
        self.is(index, &["{"]) || self.follows_block(index) || self.follows_label(index)
    }

    /// Whether this is the `else` of an `if`, or the `while` of a `do`.
    fn follows_block(&self, index: usize) -> bool {
        self.is(index, &["else", "while"])
            && self.is(index - 1, &["}"])
            && !self.is_in(index, &self.layout.starts)
    }

    /// Whether this is a loop with a name in front.
    fn follows_label(&self, index: usize) -> bool {
        index > 1 && self.is(index - 1, &[":"]) && self.is_in(index - 2, &self.layout.starts)
    }

    /// How many line breaks go in front of a token that has this many now.
    fn breaks(&self, index: usize, now: usize, has_comment: bool, starts: bool) -> usize {
        if index == 0 {
            return now;
        }
        let level = self.levels.last().expect("the file is always there");
        let is_after_open = self.is(index - 1, &["(", "[", "{"]);
        if level.is_block && level.is_long {
            // `{ }` with several lines have nothing else on the first and the last one.
            let opens = starts && self.is(index - 1, &["{"]);
            if opens || self.is(index, &["}"]) || self.is_in(index, &self.layout.starts) {
                return if is_after_open && !has_comment { 1 } else { now.max(1) };
            }
        }
        if has_comment {
            return now;
        }
        if self.is(index, &["{", ",", ";"])
            || self.follows_label(index)
            || self.follows_block(index) && self.was_long
        {
            return 0;
        }
        // Empty lines only make sense between statements or items.
        if is_after_open || !starts { now.min(1) } else { now }
    }

    fn has_space(&self, index: usize, has_comment: bool) -> bool {
        if self.is(index, &[")", "]", ",", ";"]) {
            return false;
        }
        if has_comment {
            return true;
        }
        let previous = index - 1;
        let is_number = matches!(self.tokens[previous].kind, TokenKind::Number(_));
        if self.is(index, &["."]) {
            // Otherwise, the number would go on.
            return is_number;
        }
        if self.is(index, &[".."]) {
            return is_number && self.source[..self.tokens[previous].span.end].ends_with('.');
        }
        let after = &self.source[self.tokens[index].span.start..];
        if self.is(previous, &[".."]) && after.starts_with('.') {
            return true;
        }
        if self.is(previous, &["(", "[", ".", ".."]) || self.is_in(index, &self.layout.steps) {
            return false;
        }
        if self.is_in(previous, &self.layout.signs) {
            return self.is(previous, &["-"]) && self.is(index, &["-"]);
        }
        if self.is_in(index, &self.layout.angles)
            || self.is_in(previous, &self.layout.angles) && self.is(previous, &["<"])
        {
            return false;
        }
        match self.tokens[index].kind {
            TokenKind::Symbol(":") => self.is_in(index, &self.layout.choices),
            TokenKind::Symbol("(" | "[") => {
                self.is_in(index, &self.layout.apart) || self.is(previous, &["{", "}", ";", ","])
            }
            _ => true,
        }
    }

    /// Goes to a new line, unless this is the start of the file. Returns whether it did.
    fn new_line(&mut self, breaks: usize, indent: usize) -> bool {
        if breaks == 0 || self.text.is_empty() {
            return false;
        }
        self.text += &"\n".repeat(breaks);
        self.text += &" ".repeat(indent * INDENT);
        self.line = indent;
        true
    }

    /// `gap` is where the comment is counted from.
    fn comment(&mut self, comment: &Comment, gap: usize, starts_line: bool) {
        let before = &self.source[..gap + comment.start];
        let old = width(&before[before.rfind('\n').map_or(0, |end| end + 1)..]);
        let mut lines = comment.text.lines();
        self.text += lines.next().unwrap_or("").trim_end();
        for line in lines {
            self.text.push('\n');
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            // The other lines move together with the first one.
            let mut spaces = width(&line[..line.len() - line.trim_start().len()]);
            if starts_line {
                spaces = (spaces + self.line * INDENT).saturating_sub(old);
            }
            self.text += &" ".repeat(spaces);
            self.text += text;
        }
    }

    /// Keeps track of the brackets after a token.
    fn change_level(&mut self, index: usize) {
        let line = self.line;
        if self.is_in(index, &self.layout.switches) {
            self.level().switch = Some(line);
        }
        if self.is(index, &[")", "]", "}"]) {
            let level = self.levels.pop().expect("the parser has checked the brackets");
            if level.is_block {
                self.was_long = level.is_long;
            }
        } else if self.is(index, &["(", "[", "{"]) {
            let is_block = self.is(index, &["{"]);
            let level = self.level();
            let outside = if is_block { level.switch.take().unwrap_or(level.current) } else { line };
            self.levels.push(Level {
                is_block,
                is_list: !is_block || !self.is_in(index + 1, &self.layout.starts),
                is_long: is_block && self.is_long(index),
                outside,
                inside: outside + 1,
                current: line,
                switch: None,
            });
        }
    }

    /// Whether the `}` for this `{` is on another line.
    fn is_long(&self, open: usize) -> bool {
        let mut depth = 0;
        for index in open.. {
            depth += usize::from(self.is(index, &["{"]));
            depth -= usize::from(self.is(index, &["}"]));
            if depth == 0 {
                return self.source[self.tokens[open].span.end..self.tokens[index].span.start].contains('\n');
            }
        }
        unreachable!("the parser has checked the brackets")
    }
}

/// How far spaces and tabs go to the right.
fn width(text: &str) -> usize {
    text.chars().fold(0, |width, c| if c == '\t' { (width / INDENT + 1) * INDENT } else { width + 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(source: &str, expected: &str) {
        let formatted = format(source).unwrap_or_else(|e| panic!("{}", e.render("a.spc", source)));
        assert_eq!(formatted, expected);
        assert_eq!(format(&formatted).unwrap(), expected, "the second time");
    }

    #[test]
    fn spaces() {
        check(
            "let a=1 ;num b=- a*( 2+a ) ;num [ ] c=[1,2 ];",
            "let a = 1;\nnum b = -a * (2 + a);\nnum[] c = [1, 2];\n",
        );
        check(
            "on started{f ( - 1,!a,x : 2) ; i ++; i --; i-=- - 1;}",
            "on started { f(-1, !a, x: 2); i++; i--; i -= - -1; }\n",
        );
        check(
            "fn f < T,U >( T[ ] a,ref U b=1 )->T[ ][ no_refresh ]{return a [ 0 ] . b . c( ) ;}",
            "fn f<T, U>(T[] a, ref U b = 1) -> T[] [no_refresh] { return a[0].b.c(); }\n",
        );
        check(
            "on started { for(let i in 0 .. n){} for(let i in 1. .. .5){} a = b?- 1:c ; d = 5 .abs(); }",
            "on started { for (let i in 0..n) { } for (let i in 1. .. .5) { } a = b ? -1 : c; d = 5 .abs(); }\n",
        );
        check("let a = \"b  ${ c+1 }\"  ;", "let a = \"b  ${ c+1 }\";\n");
        check("", "");
        check(" \n\n", "");
    }

    #[test]
    fn lines() {
        // A block that is on one line stays there, and every other one has a line for each statement.
        check(
            "on started {\n\n\na = 1; b = 2;\n\n\n  if (a) { c = 3; d = 4; } }",
            "on started {\n    a = 1;\n    b = 2;\n\n    if (a) { c = 3; d = 4; }\n}\n",
        );
        check("struct P { num x;\nnum y; }", "struct P {\n    num x;\n    num y;\n}\n");
        check("enum E { a, b,\nc }", "enum E {\n    a, b,\n    c\n}\n");
        check(
            "on started\n{\nif (a)\n{ b(); }\nelse\n{\nc();\n}\ndo {\nd();\n}\nwhile (e);\n}",
            "on started {\n    if (a) { b(); }\n    else {\n        c();\n    }\n    do {\n        d();\n    } while (e);\n}\n",
        );
        check(
            "on started {\nif (a) {\nb();\n}\n\nelse if (c) { d(); }\n}",
            "on started {\n    if (a) {\n        b();\n    } else if (c) { d(); }\n}\n",
        );
        check(
            "on started {\nout:\nforever {\nbreak out;\n}\n}",
            "on started {\n    out: forever {\n        break out;\n    }\n}\n",
        );
    }

    #[test]
    fn long_statements() {
        check(
            "on started {\nlet a = b +\nc\n- f(\n1,\n\n2\n)\n;\n}",
            "on started {\n    let a = b +\n        c\n        - f(\n            1,\n\n            2\n        );\n}\n",
        );
        check("let a = [[1, 2\n,3], [\n4]];", "let a = [[1, 2, 3], [\n    4]];\n");
        check(
            "on started {\nif (a &&\nb) {\nc();\n}\n}",
            "on started {\n    if (a &&\n        b) {\n        c();\n    }\n}\n",
        );
        check(
            "let a = b ? 1 :\nswitch (c) {\ncase 1,\n2 { 3 }\nelse {\n4 } };",
            "let a = b ? 1 :\n    switch (c) {\n        case 1,\n            2 { 3 }\n        else {\n            4\n        }\n    };\n",
        );
    }

    #[test]
    fn comments_stay() {
        check(
            "//a  \n\n\n\n//b\nlet a = 1;   // c\nlet b = 2; /* d */ let c = 3;\n/* e */ let d = 4;\n\n// f",
            "//a\n\n//b\nlet a = 1; // c\nlet b = 2; /* d */\nlet c = 3;\n/* e */ let d = 4;\n\n// f\n",
        );
        check(
            "on started { // a\n\n\t/* b\n\t   c\n\n\t*/\nd(/* e */ 1, 2 /* f */); // g\n// h\n\n}",
            "on started { // a\n\n    /* b\n       c\n\n    */\n    d(/* e */ 1, 2 /* f */); // g\n    // h\n}\n",
        );
        check(
            "on started {\nif (a) // why\n{\nb();\n}\n// or\nelse { c(); }\n}",
            "on started {\n    if (a) // why\n    {\n        b();\n    }\n    // or\n    else { c(); }\n}\n",
        );
        check("let a = [\n1, // one\n2 // two\n];", "let a = [\n    1, // one\n    2 // two\n];\n");
        check("// a / b\nlet a = 4 / /* c */ 2;", "// a / b\nlet a = 4 / /* c */ 2;\n");
    }

    #[test]
    fn files_keep_their_line_endings() {
        check("\u{feff}let a=1;\r\n/* b\r\n c */\r\n", "\u{feff}let a = 1;\r\n/* b\r\n c */\r\n");
    }

    #[test]
    fn mistakes_are_errors() {
        assert!(format("let a = ;").unwrap_err().message.starts_with("expected a value"));
        assert!(format("/* a").is_err());
    }
}

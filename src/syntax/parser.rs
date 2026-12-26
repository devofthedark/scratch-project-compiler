//! Recursive descent, with precedence climbing for operators.

use std::collections::BTreeSet;

use super::ast::{
    BinaryOp, Call, Case, Choice, Enum, Event, Expr, ExprKind, Field, File, ForEach, Function, Home, Item,
    Kept, Name, Param, Path, Place, Stmt, StmtKind, Struct, Type, TypeName,
};
use super::lexer::tokenize;
use super::token::{Piece, Token, TokenKind};
use crate::diagnostics::{Diagnostic, Result, Span, fail};

/// Limits that keep recursion in every stage well inside the stack that `crate::with_large_stack` provides.
const MAX_NESTING: usize = 500;
const TOO_MANY_LEVELS: &str = "a list can have lists in it, but those cannot have lists in them";
pub const MAX_EXPR_DEPTH: usize = 3000;

pub fn parse(source: &str) -> Result<Vec<Item>> {
    parse_from(source, 0)
}

/// The same if there are other files before this one. Its places count on from `start`.
pub fn parse_from(source: &str, start: usize) -> Result<Vec<Item>> {
    parse_with_layout(source, start).map(|(items, _)| items)
}

/// Where tokens are that look like others, but are written in another way. All of these are the places where they start.
#[derive(Debug, Default)]
pub struct Layout {
    /// The first tokens of everything that can have a line of its own: declarations, statements, fields and cases.
    pub starts: BTreeSet<usize>,
    /// Brackets that do not belong to the name before them, as in `if (a)` or `[1, 2]`, and not as in `f(a)` or `a[1]`.
    pub apart: BTreeSet<usize>,
    /// The `-` and `!` in front of a value.
    pub signs: BTreeSet<usize>,
    /// The `<` and `>` around the types of a function or struct.
    pub angles: BTreeSet<usize>,
    /// The two signs of `i++` and `i--`.
    pub steps: BTreeSet<usize>,
    /// The `:` of `a ? b : c`.
    pub choices: BTreeSet<usize>,
    /// The `switch` of the ones that give a value.
    pub switches: BTreeSet<usize>,
}

/// The same with the layout of the file.
pub fn parse_with_layout(source: &str, start: usize) -> Result<(Vec<Item>, Layout)> {
    let mut tokens =
        tokenize(source).map_err(|error| Diagnostic { span: error.span.shifted(start), ..error })?;
    tokens.iter_mut().for_each(|token| token.shift(start));
    let changed = BTreeSet::new();
    let home = Home { file: File { start, from_stage: false }, is_private: false };
    let layout = Layout::default();
    let mut parser = Parser { tokens, pos: 0, nesting: 0, loops: Vec::new(), changed, home, layout };
    let mut items = Vec::new();
    while parser.peek().kind != TokenKind::EndOfFile {
        parser.layout.starts.insert(parser.place());
        parser.home.is_private = parser.accept_private()?;
        items.push(if parser.at("fn") {
            Item::Function(parser.function()?)
        } else if parser.at("on") {
            Item::Event(parser.event()?)
        } else if parser.at("struct") {
            Item::Struct(parser.structure()?)
        } else if parser.at_enum() {
            Item::Enum(parser.enumeration()?)
        } else if parser.at_import() {
            Item::Import(parser.import()?)
        } else {
            Item::Statement(Box::new(parser.statement()?), parser.home)
        });
    }
    Ok((items, parser.layout))
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    nesting: usize,
    /// The loops around the current statement, from the outside in.
    loops: Vec<Loop>,
    /// The variables that something in the current function sets.
    changed: BTreeSet<String>,
    /// The one of the current declaration outside every function and `on` block.
    home: Home,
    layout: Layout,
}

/// A loop that is not over yet.
#[derive(Default)]
struct Loop {
    label: Option<String>,
    /// How many `break` and `continue` statements so far skip something in it.
    jumps: usize,
    /// How many of these leave it.
    breaks: usize,
}

/// A name in a `for` loop through a list, with what is in front of it.
struct LoopName {
    name: Name,
    ty: Option<TypeName>,
    is_list: bool,
    is_ref: bool,
    /// Whether nothing is in front of it.
    is_bare: bool,
}

impl Parser {
    /// What the token is that many places after the next one.
    fn kind(&self, offset: usize) -> Option<&TokenKind> {
        self.tokens.get(self.pos + offset).map(|token| &token.kind)
    }

    /// Whether the next token is this word, which is not a keyword, so that scripts can still use it as a name.
    fn at_word(&self, word: &str) -> bool {
        matches!(&self.peek().kind, TokenKind::Identifier(name) if name == word)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    /// Where the next token starts.
    fn place(&self) -> usize {
        self.peek().span.start
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        // The end marker is never consumed, so `peek` always has something to return.
        self.pos = (self.pos + 1).min(self.tokens.len() - 1);
        token
    }

    fn at(&self, symbol: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Symbol(s) if s == symbol)
    }

    fn accept(&mut self, symbol: &str) -> Option<Span> {
        self.at(symbol).then(|| self.advance().span)
    }

    fn previous_span(&self) -> Span {
        self.tokens[self.pos.saturating_sub(1)].span
    }

    fn expected(&self, what: &str) -> Diagnostic {
        let next = self.peek();
        let mut message = format!("expected {what}, found {}", next.kind);
        if self.at("..") {
            message +=
                "; numbers with `..` between them only work in a loop, as in `for (let i in 0..10) { }`";
        }
        Diagnostic { span: next.span, message }
    }

    fn expect(&mut self, symbol: &str) -> Result<Span> {
        self.accept(symbol).ok_or_else(|| self.expected(&format!("`{symbol}`")))
    }

    fn expect_name(&mut self, what: &str) -> Result<Name> {
        match &self.peek().kind {
            TokenKind::Identifier(text) => {
                let text = text.clone();
                Ok(Name { text, span: self.advance().span })
            }
            _ => Err(self.expected(what)),
        }
    }

    /// Runs `parse` one level deeper.
    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        if self.nesting == MAX_NESTING {
            return fail(self.peek().span, "this is nested too deeply");
        }
        self.nesting += 1;
        let result = parse(self);
        self.nesting -= 1;
        result
    }

    fn structure(&mut self) -> Result<Struct> {
        self.expect("struct")?;
        let name = self.expect_name("a name for the struct")?;
        let types = self.type_params()?;
        let open = self.expect("{")?;
        let mut fields = Vec::new();
        while self.accept("}").is_none() {
            if self.peek().kind == TokenKind::EndOfFile {
                return fail(open, "this `{` is never closed");
            }
            self.layout.starts.insert(self.place());
            let ty = self.expect_type("the type of a field (`num`, `str`, `bool` or a struct)")?;
            let (ty, is_list) = self.list_type(ty)?;
            let name = self.expect_name("the name of the field")?;
            let default = self.accept("=").map(|_| self.expression()).transpose()?;
            fields.push(Field { name, ty, is_list, default });
            self.end_of_statement()?;
        }
        if fields.is_empty() {
            return fail(name.span, "a struct needs at least one field, as in `num x;`");
        }
        // Some languages want one there.
        if self.at(";") {
            return fail(self.peek().span, "there is no `;` after the `}` of a struct");
        }
        Ok(Struct { name, home: self.home, types, fields })
    }

    /// The `[]` or `[][]` behind a type. Also returns whether it is a list of that type.
    fn list_type(&mut self, ty: TypeName) -> Result<(TypeName, bool)> {
        if self.accept("[").is_none() {
            return Ok((ty, false));
        }
        self.expect("]")?;
        // Not `[no_refresh]`.
        if !self.at("[") || self.kind(1) != Some(&TokenKind::Symbol("]")) {
            return Ok((ty, true));
        }
        self.advance();
        self.expect("]")?;
        if self.at("[") && self.kind(1) == Some(&TokenKind::Symbol("]")) {
            return fail(self.peek().span, TOO_MANY_LEVELS);
        }
        Ok((TypeName::Grid(Box::new(ty)), false))
    }

    /// Whether this is `private` in front of a declaration. It is not a keyword either.
    fn at_private(&self) -> bool {
        let starts_type = |kind: Option<&TokenKind>| {
            matches!(kind, Some(TokenKind::Symbol("let" | "num" | "str" | "bool")))
        };
        self.at_word("private")
            && match self.kind(1) {
                Some(TokenKind::Symbol("fn" | "struct" | "on")) => true,
                Some(TokenKind::Identifier(word)) => match self.kind(2) {
                    // A type and a name, or another word like this one.
                    Some(TokenKind::Identifier(_)) => true,
                    Some(TokenKind::Symbol("[")) => self.kind(3) == Some(&TokenKind::Symbol("]")),
                    Some(TokenKind::Symbol("<")) => true,
                    Some(TokenKind::Text(_)) => word == "import",
                    next => starts_type(next),
                },
                next => starts_type(next),
            }
    }

    /// `private` in front of something outside every function and `on` block.
    fn accept_private(&mut self) -> Result<bool> {
        if ["keep", "cloud", "const"].iter().any(|word| self.at_word(word))
            && matches!(self.kind(1), Some(TokenKind::Identifier(word)) if word == "private")
            && matches!(
                self.kind(2),
                Some(TokenKind::Identifier(_) | TokenKind::Symbol("let" | "num" | "str" | "bool"))
            )
        {
            return fail(self.peek().span, "`private` comes first, as in `private keep num best = 0;`");
        }
        if !self.at_private() {
            return Ok(false);
        }
        let span = self.advance().span;
        if self.at("on") {
            return fail(span, "an `on` block has no name that others could use, so it cannot be `private`");
        }
        if self.at_import() {
            let message = "an `import` cannot be `private`; write that in the other file, in front of what only that \
                           file needs";
            return fail(span, message);
        }
        Ok(true)
    }

    fn at_enum(&self) -> bool {
        self.at_word("enum")
            && matches!(self.kind(1), Some(TokenKind::Identifier(_)))
            && self.kind(2) == Some(&TokenKind::Symbol("{"))
    }

    /// `import` is not a keyword either.
    fn at_import(&self) -> bool {
        let is_text = matches!(self.kind(1), Some(TokenKind::Text(_) | TokenKind::Template(_)));
        // As in other languages, which have names there.
        let is_name = matches!(self.kind(1), Some(TokenKind::Identifier(_)))
            && matches!(self.kind(2), Some(TokenKind::Symbol(";" | "." | ",") | TokenKind::Identifier(_)));
        self.at_word("import") && (is_text || is_name)
    }

    fn import(&mut self) -> Result<Name> {
        self.advance();
        let Token { kind, span, .. } = self.advance();
        let text = match kind {
            TokenKind::Text(text) => text,
            TokenKind::Identifier(name) => {
                return fail(
                    span,
                    format!("write the path of the file in quotes, as in `import \"{name}.spc\";`"),
                );
            }
            _ => return fail(span, "the path has to be written out, without `${...}`"),
        };
        self.end_of_statement()?;
        Ok(Name { text, span })
    }

    fn enumeration(&mut self) -> Result<Enum> {
        self.advance();
        let name = self.expect_name("a name for the enum")?;
        self.expect("{")?;
        let mut values = Vec::new();
        while self.accept("}").is_none() {
            values.push(self.expect_name("a name for a value of the enum")?);
            if self.at("=") {
                let message = "the values of an enum are only names; for numbers or text, use `const`";
                return fail(self.peek().span, message);
            }
            if !self.at("}") {
                self.accept(",").ok_or_else(|| self.expected("`,` or `}`"))?;
            }
        }
        if values.is_empty() {
            return fail(name.span, "an enum needs at least one value, as in `enum State { menu, playing }`");
        }
        if self.at(";") {
            return fail(self.peek().span, "there is no `;` after the `}` of an enum");
        }
        Ok(Enum { name, home: self.home, values })
    }

    fn function(&mut self) -> Result<Function> {
        self.expect("fn")?;
        let name = self.expect_name("a function name")?;
        let types = self.type_params()?;
        self.expect("(")?;
        let mut params = Vec::new();
        while self.accept(")").is_none() {
            let mut param = self.param()?;
            param.default = self.accept("=").map(|_| self.expression()).transpose()?;
            params.push(param);
            if !self.at(")") {
                self.accept(",").ok_or_else(|| self.expected("`,` or `)`"))?;
            }
        }
        let (mut returns, mut returns_list) = (None, false);
        if self.accept("->").is_some() {
            let mut ty = self.expect_type("a return type (`num`, `str`, `bool` or a struct)")?;
            // Not `[no_refresh]`.
            if self.at("[") && self.kind(1) == Some(&TokenKind::Symbol("]")) {
                (ty, returns_list) = self.list_type(ty)?;
            }
            returns = Some(ty);
        }
        let (mut stdcall, mut no_refresh) = (false, false);
        if let Some(open) = self.accept("[") {
            self.layout.apart.insert(open.start);
            stdcall = self.accept("stdcall").is_some();
            // Not a keyword, so that scripts can still use the name for something else.
            no_refresh = self.at_word("no_refresh");
            if stdcall == no_refresh {
                return Err(self.expected(if stdcall { "`]`" } else { "`stdcall` or `no_refresh`" }));
            }
            if no_refresh {
                self.advance();
            }
            self.expect("]")?;
        }
        self.changed.clear();
        let body = self.block()?;
        let changed = std::mem::take(&mut self.changed);
        let home = self.home;
        Ok(Function { name, home, types, params, returns, returns_list, stdcall, no_refresh, body, changed })
    }

    /// One parameter of a function, or one value that comes with a message.
    fn param(&mut self) -> Result<Param> {
        let reference = self.accept_ref();
        let ty = match self.accept_type() {
            Some(ty) => Some(ty),
            None => self.accept_struct_type()?,
        };
        let ty = ty.ok_or_else(|| self.expected("a parameter type (`num`, `str`, `bool` or a struct)"))?;
        let (ty, is_list) = self.list_type(ty)?;
        if let Some(span) = reference
            && (is_list || matches!(ty, TypeName::Grid(_)))
        {
            return fail(span, "a function always gets the list itself, so there is no `ref` for lists");
        }
        let name = self.expect_name("a parameter name")?;
        Ok(Param { name, ty, is_list, is_ref: reference.is_some(), default: None })
    }

    /// Whether a type and a name come next, and not a value. `num(...)` is a value.
    fn at_param(&self) -> bool {
        match self.kind(0) {
            Some(TokenKind::Symbol("num" | "str" | "bool")) => self.kind(1) != Some(&TokenKind::Symbol("(")),
            Some(TokenKind::Identifier(_)) => {
                let Some(next) = self.after_type(0) else { return false };
                match self.kind(next) {
                    Some(TokenKind::Identifier(_) | TokenKind::Symbol("num" | "str" | "bool")) => true,
                    Some(TokenKind::Symbol("[")) => self.kind(next + 1) == Some(&TokenKind::Symbol("]")),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn event(&mut self) -> Result<Event> {
        self.expect("on")?;
        let name = self.expect_name("an event, such as `started`")?;
        let (mut args, mut params) = (Vec::new(), Vec::new());
        if self.accept("(").is_some() && self.accept(")").is_none() {
            loop {
                if !params.is_empty() || self.at_param() {
                    params.push(self.param()?);
                } else {
                    args.push(self.expression()?);
                }
                if self.at("=") && !params.is_empty() {
                    let message = "every `send` has to bring this value, so it cannot have one to start from";
                    return fail(self.peek().span, message);
                }
                if self.at(":") {
                    let label = self.previous_span();
                    return fail(label, "an event does not take names in front of its values");
                }
                if self.accept(")").is_some() {
                    break;
                }
                self.accept(",").ok_or_else(|| self.expected("`,` or `)`"))?;
            }
        }
        Ok(Event { name, home: self.home, args, params, body: self.block()? })
    }

    /// `ref` in front of the type of a parameter. Not a keyword, so that scripts can still use the name for something
    /// else, even for a struct.
    fn accept_ref(&mut self) -> Option<Span> {
        let is_ref = self.at_word("ref")
            && match self.kind(1)? {
                TokenKind::Symbol("num" | "str" | "bool") => true,
                TokenKind::Identifier(_) => {
                    matches!(self.kind(2)?, TokenKind::Identifier(_) | TokenKind::Symbol("[" | "<"))
                }
                _ => false,
            };
        is_ref.then(|| self.advance().span)
    }

    fn accept_type(&mut self) -> Option<TypeName> {
        [("num", Type::Num), ("str", Type::Str), ("bool", Type::Bool)]
            .into_iter()
            .find_map(|(word, ty)| self.accept(word).map(|_| TypeName::Plain(ty)))
    }

    /// The names between `<` and `>` in a declaration, which stand for any type.
    fn type_params(&mut self) -> Result<Vec<Name>> {
        let mut types = Vec::new();
        if let Some(open) = self.accept("<") {
            loop {
                types.push(self.expect_name("a name for a type, as in `<T>`")?);
                if self.accept(",").is_none() {
                    break;
                }
            }
            let close = self.expect(">")?;
            self.layout.angles.extend([open.start, close.start]);
        }
        Ok(types)
    }

    /// The types between `<` and `>` behind the name of a struct.
    fn type_args(&mut self) -> Result<Vec<TypeName>> {
        let open = self.expect("<")?;
        let mut types = Vec::new();
        loop {
            types.push(self.nested(|parser| parser.expect_type("a type, as in `<num>`"))?);
            if self.at("[") {
                let message = "a list cannot stand between `<` and `>`; let the struct have the list, as in \
                               `struct Box<T> { T[] items; }`";
                return fail(self.peek().span, message);
            }
            if self.accept(",").is_none() {
                break;
            }
        }
        let close = self.accept(">").ok_or_else(|| self.expected("`,` or `>`"))?;
        self.layout.angles.extend([open.start, close.start]);
        Ok(types)
    }

    /// A type without `[]`.
    fn expect_type(&mut self, what: &str) -> Result<TypeName> {
        if let Some(ty) = self.accept_type() {
            return Ok(ty);
        }
        let name = self.expect_name(what)?;
        Ok(if self.at("<") { TypeName::Of(name, self.type_args()?) } else { TypeName::Named(name) })
    }

    /// The place of the token after the type that may start here, without the `[]` behind it.
    fn after_type(&self, offset: usize) -> Option<usize> {
        self.after_type_in(offset, 0)
    }

    fn after_type_in(&self, offset: usize, depth: usize) -> Option<usize> {
        const MAX_DEPTH: usize = 50;
        match self.kind(offset)? {
            TokenKind::Symbol("num" | "str" | "bool") => return Some(offset + 1),
            TokenKind::Identifier(_) if depth < MAX_DEPTH => {}
            _ => return None,
        }
        let mut next = offset + 1;
        if self.kind(next) != Some(&TokenKind::Symbol("<")) {
            return Some(next);
        }
        loop {
            next = self.after_type_in(next + 1, depth + 1)?;
            match self.kind(next)? {
                TokenKind::Symbol(",") => {}
                TokenKind::Symbol(">") => return Some(next + 1),
                _ => return None,
            }
        }
    }

    /// Whether this is a new struct with its types, as in `Stack<num>([])`, and not a comparison.
    fn at_typed_call(&self) -> bool {
        self.kind(1) == Some(&TokenKind::Symbol("<"))
            && self.after_type(0).is_some_and(|next| self.kind(next) == Some(&TokenKind::Symbol("(")))
    }

    /// The name of a struct, if another name or `[]` follows it on the same line.
    fn accept_struct_type(&mut self) -> Result<Option<TypeName>> {
        let is_name = matches!(self.kind(0), Some(TokenKind::Identifier(_)));
        let Some(next) = self.tokens.get(self.pos + 1).filter(|_| is_name) else { return Ok(None) };
        let is_type = match next.kind {
            TokenKind::Identifier(_) => !next.on_new_line,
            TokenKind::Symbol("[") => self.kind(2) == Some(&TokenKind::Symbol("]")),
            TokenKind::Symbol("<") => true,
            _ => false,
        };
        if is_type { self.expect_type("a type").map(Some) } else { Ok(None) }
    }

    /// The same at the start of a statement, where it has to look like a declaration.
    fn accept_declared_type(&mut self) -> Result<Option<TypeName>> {
        let is_declaration = match self.kind(1) {
            Some(TokenKind::Identifier(_)) => {
                matches!(self.kind(2), Some(TokenKind::Symbol("=" | ";")))
            }
            // No statement starts with a comparison.
            Some(TokenKind::Symbol("<")) => !self.at_typed_call(),
            // `name[] = ...` is more likely a forgotten index.
            _ => match self.kind(3) {
                Some(TokenKind::Identifier(_)) => true,
                Some(TokenKind::Symbol("[")) => self.kind(4) == Some(&TokenKind::Symbol("]")),
                _ => false,
            },
        };
        if is_declaration { self.accept_struct_type() } else { Ok(None) }
    }

    fn block(&mut self) -> Result<Vec<Stmt>> {
        let open = self.expect("{")?;
        self.nested(|p| {
            let nesting = p.nesting;
            let mut statements = Vec::new();
            while p.accept("}").is_none() {
                if p.peek().kind == TokenKind::EndOfFile {
                    return fail(open, "this `{` is never closed");
                }
                p.layout.starts.insert(p.place());
                let jumps = p.jumps();
                statements.push(p.statement()?);
                if p.jumps() != jumps {
                    // What comes after a jump ends up inside an `if` block.
                    p.nesting = (p.nesting + 1).min(MAX_NESTING);
                }
            }
            p.nesting = nesting;
            Ok(statements)
        })
    }

    /// How many jumps the innermost loop has so far.
    fn jumps(&self) -> usize {
        self.loops.last().map_or(0, |innermost| innermost.jumps)
    }

    fn loop_body(&mut self, label: Option<&Name>) -> Result<Vec<Stmt>> {
        self.breakable_body(label).map(|(body, _)| body)
    }

    /// Also returns whether a `break` in it can leave the loop.
    fn breakable_body(&mut self, label: Option<&Name>) -> Result<(Vec<Stmt>, bool)> {
        self.loops.push(Loop { label: label.map(|label| label.text.clone()), ..Loop::default() });
        let body = self.block()?;
        let innermost = self.loops.pop().expect("it was just added");
        Ok((body, innermost.breaks > 0))
    }

    /// `break` or `continue`, which can have the name of a loop behind it.
    fn jump(&mut self, word: &str) -> Result<StmtKind> {
        let start = self.advance().span;
        if self.loops.is_empty() {
            return fail(start, format!("`{word}` only works inside a loop"));
        }
        let has_label = matches!(self.peek().kind, TokenKind::Identifier(_)) && !self.starts_new_line();
        let label = if has_label { Some(self.expect_name("the name of a loop")?) } else { None };
        let target = match &label {
            None => self.loops.len() - 1,
            Some(name) => {
                let is_meant = |other: &Loop| other.label.as_ref() == Some(&name.text);
                match self.loops.iter().position(is_meant) {
                    Some(target) => target,
                    None => {
                        let message = format!(
                            "no loop around this is called `{0}`; write the name in front of one, as in `{0}: while \
                             (true) {{ }}`",
                            name.text
                        );
                        return fail(name.span, message);
                    }
                }
            }
        };
        for (index, other) in self.loops.iter_mut().enumerate().skip(target) {
            other.jumps += 1;
            other.breaks += usize::from(word == "break" || index > target);
        }
        self.end_of_statement()?;
        // For the innermost loop, the name changes nothing.
        let label = label.filter(|_| target + 1 < self.loops.len());
        Ok(if word == "break" { StmtKind::Break(label) } else { StmtKind::Continue(label) })
    }

    /// `name: ` in front of a loop.
    fn labeled(&mut self) -> Result<StmtKind> {
        let label = self.expect_name("a name for the loop")?;
        self.expect(":")?;
        if self.loops.iter().any(|other| other.label.as_ref() == Some(&label.text)) {
            return fail(label.span, format!("a loop around this is called `{}` already", label.text));
        }
        let body = Box::new(self.statement_of(Some(&label))?);
        Ok(StmtKind::Labeled { label, body })
    }

    /// Whether the next token starts a loop.
    fn at_loop(&self) -> bool {
        match &self.peek().kind {
            TokenKind::Symbol("while" | "for") => true,
            TokenKind::Identifier(word) if word == "repeat" => self.at_block_after_brackets(),
            TokenKind::Identifier(word) if word == "forever" || word == "do" => {
                self.kind(1) == Some(&TokenKind::Symbol("{"))
            }
            _ => false,
        }
    }

    fn statement(&mut self) -> Result<Stmt> {
        self.statement_of(None)
    }

    /// The same for a loop with this name in front.
    fn statement_of(&mut self, label: Option<&Name>) -> Result<Stmt> {
        let start = self.peek().span;
        if self.at_import() {
            return fail(start, "`import` goes outside every function and `on` block");
        }
        if self.at_private() {
            let message =
                "`private` only works outside every `{ }`; nothing else can use what is in here anyway";
            return fail(start, message);
        }
        if let Some(label) = label
            && !self.at_loop()
        {
            let message = format!(
                "only a loop can have a name in front of it, as in `{}: while (true) {{ }}`",
                label.text
            );
            return fail(label.span, message);
        }
        let kind = match self.peek().kind.clone() {
            TokenKind::Identifier(_) if self.kind(1) == Some(&TokenKind::Symbol(":")) => self.labeled()?,
            TokenKind::Symbol("if") => {
                let condition = self.condition()?;
                let body = self.block()?;
                let otherwise = self.otherwise()?;
                StmtKind::If { condition, body, otherwise }
            }
            TokenKind::Symbol("while") => {
                let condition = self.condition()?;
                StmtKind::While { condition, body: self.loop_body(label)? }
            }
            TokenKind::Symbol(word @ ("break" | "continue")) => self.jump(word)?,
            TokenKind::Symbol("for") if self.at_for_each() => self.for_each(label)?,
            TokenKind::Identifier(word) if word == "repeat" && self.at_block_after_brackets() => {
                let count = self.condition()?;
                let (body, has_break) = self.breakable_body(label)?;
                StmtKind::Repeat { count, body, has_break }
            }
            TokenKind::Identifier(word)
                if word == "forever" && self.kind(1) == Some(&TokenKind::Symbol("{")) =>
            {
                self.advance();
                let condition = Expr { kind: ExprKind::Bool(true), span: start, depth: 0 };
                StmtKind::While { condition, body: self.loop_body(label)? }
            }
            TokenKind::Identifier(word) if word == "do" && self.kind(1) == Some(&TokenKind::Symbol("{")) => {
                self.advance();
                let body = self.loop_body(label)?;
                if !self.at("while") {
                    return Err(self.expected("`while (condition);` after the `}` of `do`"));
                }
                let condition = self.condition()?;
                self.end_of_statement()?;
                StmtKind::DoWhile { body, condition }
            }
            TokenKind::Identifier(word) if word == "switch" && self.at_block_after_brackets() => {
                let (value, cases, otherwise) = self.switch("statements", "`case 1 { }`", Self::block)?;
                let cases = cases.into_iter().map(|(values, body)| Case { values, body }).collect();
                StmtKind::Switch { value, cases, otherwise }
            }
            TokenKind::Symbol("for") => {
                self.advance();
                let (start, condition, step) = self.for_parts().map_err(|mut error| {
                    if error.message.starts_with("expected ") {
                        error.message += "; a `for` loop looks like `for (let i = 0; i < 10; i++) { }`";
                    }
                    error
                })?;
                StmtKind::For {
                    start: Box::new(start),
                    condition,
                    step: Box::new(step),
                    body: self.loop_body(label)?,
                }
            }
            TokenKind::Symbol("fn") => {
                return fail(start, "functions can only be declared at the top level");
            }
            TokenKind::Symbol("on") => {
                return fail(start, "an `on` block cannot be inside another block");
            }
            TokenKind::Symbol("struct") => {
                return fail(start, "structs can only be declared at the top level");
            }
            _ if self.at_enum() => {
                return fail(start, "enums can only be declared at the top level");
            }
            _ => {
                let kind = self.simple_statement()?;
                self.end_of_statement()?;
                kind
            }
        };
        Ok(Stmt { kind, span: start.to(self.previous_span()) })
    }

    /// Whether `for (` starts a loop over a list, with `in` after the name.
    fn at_for_each(&self) -> bool {
        if self.kind(1) != Some(&TokenKind::Symbol("(")) {
            return false;
        }
        for offset in 2.. {
            match self.kind(offset) {
                Some(TokenKind::Symbol("let" | "num" | "str" | "bool" | "[" | "]" | "," | "<" | ">")) => {}
                Some(TokenKind::Identifier(word)) => {
                    if word == "in"
                        && offset > 2
                        && matches!(self.kind(offset - 1), Some(TokenKind::Identifier(_)))
                    {
                        return true;
                    }
                }
                _ => return false,
            }
        }
        unreachable!("the tokens end")
    }

    fn for_each(&mut self, label: Option<&Name>) -> Result<StmtKind> {
        self.advance();
        self.layout.apart.insert(self.place());
        self.advance();
        let first = self.loop_name()?;
        if first.is_bare {
            let message = format!(
                "write `let` in front of the name, as in `for (let {} in list) {{ }}`",
                first.name.text
            );
            return fail(first.name.span, message);
        }
        let (index, item) = match self.accept(",") {
            None => (None, first),
            Some(_) => {
                let item = self.loop_name()?;
                let LoopName { name, ty, is_list, is_ref, .. } = first;
                if is_ref {
                    let message = format!(
                        "the first name is the number of the item; for the item itself, write `for (let {}, ref {} in \
                         list) {{ }}`",
                        name.text, item.name.text
                    );
                    return fail(name.span, message);
                }
                if is_list || !matches!(ty, None | Some(TypeName::Plain(Type::Num))) {
                    let message = format!(
                        "the first name is the number of the item, so write `let {0}` or `num {0}`",
                        name.text
                    );
                    return fail(name.span, message);
                }
                (Some(name), item)
            }
        };
        if !self.at_word("in") {
            return Err(self.expected("`in`"));
        }
        self.advance();
        let list = self.expression()?;
        let end = self.accept("..").map(|_| self.expression()).transpose()?;
        self.expect(")")?;
        let LoopName { name, ty, is_list, is_ref, .. } = item;
        let body = self.loop_body(label)?;
        Ok(StmtKind::ForEach(ForEach { index, name, ty, is_list, is_ref, list, end, body }))
    }

    /// A name in such a loop, with `let`, `ref` or a type in front of it.
    fn loop_name(&mut self) -> Result<LoopName> {
        let is_word = |kind: Option<&TokenKind>, word: &str| matches!(kind, Some(TokenKind::Identifier(other)) if other == word);
        let is_let = self.accept("let").is_some();
        let is_ref = !is_let
            && self.at_word("ref")
            && match self.kind(1) {
                Some(TokenKind::Symbol("num" | "str" | "bool")) => true,
                Some(TokenKind::Identifier(_)) => !is_word(self.kind(1), "in") || is_word(self.kind(2), "in"),
                _ => false,
            };
        if is_ref {
            self.advance();
        }
        // The name can be `in` too.
        let is_struct = matches!(self.kind(0), Some(TokenKind::Identifier(_)))
            && match self.kind(1) {
                Some(TokenKind::Symbol("[" | "<")) => true,
                Some(TokenKind::Identifier(_)) => !is_word(self.kind(1), "in") || is_word(self.kind(2), "in"),
                _ => false,
            };
        let ty = match self.accept_type() {
            None if is_struct && !is_let => Some(self.expect_type("a type")?),
            ty => ty.filter(|_| !is_let),
        };
        let (ty, is_list) = match ty {
            Some(ty) => self.list_type(ty).map(|(ty, is_list)| (Some(ty), is_list))?,
            None => (None, false),
        };
        let name = self.expect_name("a variable name")?;
        let is_bare = !is_let && !is_ref && ty.is_none();
        Ok(LoopName { name, ty, is_list, is_ref, is_bare })
    }

    /// The place of the token after the brackets that follow the next word, if it has any. Not if there is a `{`, `}` or
    /// `;` in them.
    fn after_brackets(&self) -> Option<usize> {
        if self.kind(1) != Some(&TokenKind::Symbol("(")) {
            return None;
        }
        let mut open = 0;
        for offset in 1.. {
            match self.kind(offset) {
                Some(TokenKind::Symbol("(")) => open += 1,
                Some(TokenKind::Symbol(")")) => open -= 1,
                None | Some(TokenKind::EndOfFile | TokenKind::Symbol("{" | "}" | ";")) => return None,
                _ => {}
            }
            if open == 0 {
                return Some(offset + 1);
            }
        }
        unreachable!("the tokens end")
    }

    /// Whether the next word has brackets behind it, and then something that is not the end of a call.
    fn at_block_after_brackets(&self) -> bool {
        self.after_brackets()
            .is_some_and(|next| !matches!(self.kind(next), Some(TokenKind::Symbol(";" | "."))))
    }

    /// Whether a `switch` comes next that gives a value. Scripts can also have a function with that name.
    fn at_switch_value(&self) -> bool {
        self.at_word("switch")
            && self.after_brackets().is_some_and(|next| {
                self.kind(next) == Some(&TokenKind::Symbol("{"))
                    && match self.kind(next + 1) {
                        Some(TokenKind::Identifier(word)) => word == "case" || word == "default",
                        Some(TokenKind::Symbol(word)) => *word == "else",
                        _ => false,
                    }
            })
    }

    /// The parts of a `switch`. `body` reads what a `case` has in its `{ }`, and `what` says what that is.
    #[allow(clippy::type_complexity)]
    fn switch<T>(
        &mut self,
        what: &str,
        example: &str,
        body: impl Fn(&mut Self) -> Result<T>,
    ) -> Result<(Expr, Vec<(Vec<Expr>, T)>, Option<T>)> {
        let value = self.condition()?;
        let open = self.expect("{")?;
        let nesting = self.nesting;
        let (mut cases, mut otherwise) = (Vec::new(), None);
        loop {
            if self.accept("}").is_some() {
                break;
            }
            if self.peek().kind == TokenKind::EndOfFile {
                return fail(open, "this `{` is never closed");
            }
            if self.at_word("default") {
                return fail(self.peek().span, "write `else { }` for everything that has no `case`");
            }
            self.layout.starts.insert(self.place());
            if self.accept("else").is_some() {
                otherwise = Some(body(self)?);
                if !self.at("}") {
                    return fail(self.peek().span, "the `else` has to come last in a `switch`");
                }
                continue;
            }
            if !self.at_word("case") {
                return Err(self.expected(example));
            }
            self.advance();
            let mut values = vec![self.expression()?];
            while self.accept(",").is_some() {
                values.push(self.expression()?);
            }
            if self.at(":") {
                let message = format!(
                    "a `case` has its {what} in `{{ }}`, as in {example}, and needs no `break` at the end"
                );
                return fail(self.peek().span, message);
            }
            cases.push((values, body(self)?));
            // Each one ends up in the `else` of the one before it.
            self.nesting = (self.nesting + 1).min(MAX_NESTING);
        }
        self.nesting = nesting;
        if cases.is_empty() {
            return fail(open, format!("a `switch` needs at least one `case`, as in {example}"));
        }
        Ok((value, cases, otherwise))
    }

    /// The value in `{ }` that a `case` has if the `switch` gives a value.
    fn value_in_block(&mut self) -> Result<Expr> {
        self.expect("{")?;
        let value = self.expression()?;
        if self.at(";") {
            let message = "this `switch` gives a value, so each `{ }` in it has only a value, without a `;`";
            return fail(self.peek().span, message);
        }
        self.expect("}")?;
        Ok(value)
    }

    fn switch_value(&mut self) -> Result<Expr> {
        let start = self.peek().span;
        self.layout.switches.insert(start.start);
        let (value, cases, otherwise) =
            self.nested(|p| p.switch("value", "`case 1 { \"a\" }`", Self::value_in_block))?;
        let inside = cases.iter().flat_map(|(values, value)| values.iter().chain([value]));
        let deepest = inside.chain([&value]).chain(&otherwise).map(|value| value.depth).max().unwrap_or(0);
        // Each one ends up behind the one before it.
        let depth = deepest + cases.len();
        let cases = cases.into_iter().map(|(values, value)| Choice { values, value }).collect();
        let kind = ExprKind::Switch { value: Box::new(value), cases, otherwise: otherwise.map(Box::new) };
        node(kind, start.to(self.previous_span()), depth)
    }

    /// The `else` part of an `if`, which may be missing.
    fn otherwise(&mut self) -> Result<Vec<Stmt>> {
        if self.accept("else").is_none() {
            Ok(Vec::new())
        } else if self.at("if") {
            Ok(vec![self.nested(Self::statement)?])
        } else {
            self.block()
        }
    }

    /// The condition of an `if` or `while`, with the word before it.
    fn condition(&mut self) -> Result<Expr> {
        self.advance();
        let open = self.expect("(")?;
        self.layout.apart.insert(open.start);
        let condition = self.expression()?;
        self.expect(")")?;
        Ok(condition)
    }

    /// What a `for` loop has between its brackets.
    fn for_parts(&mut self) -> Result<(Stmt, Expr, Stmt)> {
        let open = self.expect("(")?;
        self.layout.apart.insert(open.start);
        let start = self.for_part()?;
        if !matches!(start.kind, StmtKind::Declare { .. } | StmtKind::Assign { op: None, .. }) {
            return fail(start.span, "the first part of a `for` loop sets a variable, as in `let i = 0`");
        }
        self.expect(";")?;
        let condition = self.expression()?;
        self.expect(";")?;
        let step = self.for_part()?;
        if matches!(step.kind, StmtKind::Declare { .. } | StmtKind::Constant { .. } | StmtKind::Return(_)) {
            return fail(step.span, "the last part of a `for` loop changes a variable, as in `i++`");
        }
        self.expect(")")?;
        Ok((start, condition, step))
    }

    fn for_part(&mut self) -> Result<Stmt> {
        let start = self.peek().span;
        let kind = self.simple_statement()?;
        Ok(Stmt { kind, span: start.to(self.previous_span()) })
    }

    /// `keep` or `cloud` in front of a declaration. Like `ref`, these are not keywords.
    fn accept_kept(&mut self) -> Option<(Kept, Span)> {
        let kept = match self.kind(0)? {
            TokenKind::Identifier(name) if name == "keep" => Kept::Keep,
            TokenKind::Identifier(name) if name == "cloud" => Kept::Cloud,
            _ => return None,
        };
        let is_declaration = match self.kind(1)? {
            TokenKind::Symbol("let" | "num" | "str" | "bool") => true,
            // The name of a struct. `keep x = ...` declares an `x` whose type is called `keep`.
            TokenKind::Identifier(_) => match self.kind(2)? {
                TokenKind::Identifier(_) => true,
                TokenKind::Symbol("[") => matches!(self.kind(3)?, TokenKind::Symbol("]")),
                TokenKind::Symbol("<") => true,
                _ => false,
            },
            _ => false,
        };
        is_declaration.then(|| (kept, self.advance().span))
    }

    /// `const` in front of a type or name. Not a keyword either.
    fn accept_constant(&mut self) -> bool {
        let next = self.kind(1);
        let is_constant = self.at_word("const")
            && matches!(
                next,
                Some(TokenKind::Identifier(_) | TokenKind::Symbol("let" | "num" | "str" | "bool"))
            );
        if is_constant {
            self.advance();
        }
        is_constant
    }

    fn simple_statement(&mut self) -> Result<StmtKind> {
        if self.accept_constant() {
            let ty = match self.accept_type() {
                Some(ty) => Some(ty),
                None => self.accept_struct_type()?,
            };
            let (ty, is_list) = match ty {
                Some(ty) => self.list_type(ty).map(|(ty, is_list)| (Some(ty), is_list))?,
                None => (None, false),
            };
            let name = self.expect_name("a name for the constant")?;
            self.expect("=")?;
            return Ok(StmtKind::Constant { name, ty, is_list, value: self.expression()? });
        }
        let kept = self.accept_kept();
        let is_let = self.accept("let").is_some();
        let ty = match if is_let { None } else { self.accept_type() } {
            None if !is_let => self.accept_declared_type()?,
            ty => ty,
        };
        if is_let || ty.is_some() {
            let (ty, is_list) = match ty {
                Some(ty) => self.list_type(ty).map(|(ty, is_list)| (Some(ty), is_list))?,
                None => (None, false),
            };
            let name = self.expect_name("a variable name")?;
            if self.at(";") {
                if is_let {
                    let message = format!(
                        "there is no value here that shows the type of `{0}`; write it down instead of `let`, as in \
                         `num {0};`",
                        name.text
                    );
                    return fail(name.span, message);
                }
                let value = Expr { kind: ExprKind::Nothing, span: name.span, depth: 0 };
                return Ok(StmtKind::Declare { name, ty, is_list, value, kept });
            }
            self.expect("=")?;
            return Ok(StmtKind::Declare { name, ty, is_list, value: self.expression()?, kept });
        }
        if self.accept("return").is_some() {
            let value = if self.at(";") { None } else { Some(self.expression()?) };
            return Ok(StmtKind::Return(value));
        }
        if let Some(sign) = self.double_sign(self.pos) {
            return fail(
                self.peek().span,
                format!("write the `{sign}{sign}` after the name, as in `i{sign}{sign}`"),
            );
        }
        let start = self.pos;
        if self.at_typed_call() {
            return self.method_statement(start);
        }
        let name = self.expect_name("a statement")?;
        if self.at("(") {
            let call = self.call(name)?;
            // Reads it again, together with what follows.
            return if self.at(".") { self.method_statement(start) } else { Ok(StmtKind::Call(call)) };
        }
        let mut path = Path { name, fields: Vec::new() };
        let mut index = if self.at("[") { Some(self.index()?) } else { None };
        let mut column = if index.is_some() { self.column()? } else { None };
        let (mut between, mut fields) = (Vec::new(), Vec::new());
        while self.accept(".").is_some() {
            let field = self.field()?;
            if self.at("(") {
                return self.method_statement(start);
            }
            match index {
                Some(_) => fields.push(field),
                None => path.fields.push(field),
            }
            if self.at("[") {
                if index.is_none() {
                    index = Some(self.index()?);
                    column = self.column()?;
                    continue;
                }
                if column.is_some() {
                    return fail(self.peek().span, TOO_MANY_LEVELS);
                }
                between = std::mem::take(&mut fields);
                column = Some(Box::new(self.index()?));
                if self.at("[") {
                    return fail(self.peek().span, TOO_MANY_LEVELS);
                }
            }
        }
        if index.is_none() {
            self.changed.insert(path.name.text.clone());
        }
        let is_variable = index.is_none() && path.fields.is_empty();
        let (op, value) = self.assigned(if is_variable { "`=` or `(`" } else { "`=`" })?;
        Ok(StmtKind::Assign { place: Place { path, index, column, between, fields }, op, value })
    }

    /// A statement such as `x.f();` or `f().g();`, which starts at this token. Only the last part shows what it is.
    fn method_statement(&mut self, start: usize) -> Result<StmtKind> {
        self.pos = start;
        match self.with_fields()?.kind {
            ExprKind::Call(call) => Ok(StmtKind::Call(call)),
            _ => Err(self.expected("`(`")),
        }
    }

    /// What follows the variable in `x = 1`, `x += 1` or `x++`.
    fn assigned(&mut self, expected: &str) -> Result<(Option<BinaryOp>, Expr)> {
        if self.accept("=").is_some() {
            return Ok((None, self.expression()?));
        }
        if let Some(sign) = self.double_sign(self.pos) {
            let (first, second) = (self.advance().span, self.advance().span);
            self.layout.steps.extend([first.start, second.start]);
            let span = first.to(second);
            let (op, _) = BinaryOp::from_symbol(sign).expect("both signs are operators");
            return Ok((
                Some(op),
                Expr { kind: ExprKind::Number { value: 1.0, has_point: false }, span, depth: 0 },
            ));
        }
        let TokenKind::Symbol(symbol) = self.peek().kind else { return Err(self.expected(expected)) };
        let Some((op, _)) = symbol.strip_suffix('=').and_then(BinaryOp::from_symbol) else {
            return Err(self.expected(expected));
        };
        self.advance();
        let value = self.expression()?;
        // The operator adds a level.
        check_depth(value.depth, value.span)?;
        Ok((Some(op), value))
    }

    /// The sign, if there is `++` or `--` at this token. Only the start of a statement can have one, so this is not a
    /// symbol of its own.
    fn double_sign(&self, pos: usize) -> Option<&'static str> {
        let (first, second) = (self.tokens.get(pos)?, self.tokens.get(pos + 1)?);
        match (&first.kind, &second.kind) {
            (TokenKind::Symbol(sign @ ("+" | "-")), TokenKind::Symbol(other))
                if sign == other && first.span.end == second.span.start =>
            {
                Some(sign)
            }
            _ => None,
        }
    }

    fn end_of_statement(&mut self) -> Result<()> {
        if self.accept(";").is_some() {
            return Ok(());
        }
        let previous = self.previous_span();
        let mut error = self.expected("`;`");
        // A forgotten `;` belongs at the end of its own line, not wherever the next token happens to be.
        if self.starts_new_line() {
            error.span = Span { start: previous.end, end: previous.end };
        }
        Err(error)
    }

    /// The number of an item, with the brackets around it.
    fn index(&mut self) -> Result<Expr> {
        self.expect("[")?;
        let index = self.expression()?;
        self.expect("]")?;
        Ok(index)
    }

    /// The second number of `list[0][1]`, if there is one.
    fn column(&mut self) -> Result<Option<Box<Expr>>> {
        if !self.at("[") {
            return Ok(None);
        }
        let column = self.index()?;
        if self.at("[") {
            return fail(self.peek().span, TOO_MANY_LEVELS);
        }
        Ok(Some(Box::new(column)))
    }

    /// The name of a field after its `.`.
    fn field(&mut self) -> Result<Name> {
        self.expect_name("the name of a field")
    }

    /// The items of a list after its `[`. A comma after the last one is fine.
    fn items(&mut self) -> Result<Vec<Expr>> {
        let mut items = Vec::new();
        while self.accept("]").is_none() {
            items.push(self.expression()?);
            if !self.at("]") {
                self.accept(",").ok_or_else(|| self.expected("`,` or `]`"))?;
            }
        }
        Ok(items)
    }

    fn call(&mut self, name: Name) -> Result<Call> {
        self.expect("(")?;
        let (mut args, mut labels) = (Vec::new(), Vec::new());
        if self.accept(")").is_none() {
            loop {
                let is_label =
                    self.tokens.get(self.pos + 1).is_some_and(|next| next.kind == TokenKind::Symbol(":"));
                let label =
                    if is_label { Some(self.expect_name("the name of a field or parameter")?) } else { None };
                self.accept(":");
                labels.push(label);
                args.push(self.expression()?);
                if self.accept(")").is_some() {
                    break;
                }
                self.accept(",").ok_or_else(|| self.expected("`,` or `)`"))?;
            }
        }
        Ok(Call::new(name, args, labels))
    }

    fn expression(&mut self) -> Result<Expr> {
        self.nested(|p| {
            let condition = p.binary(0)?;
            if p.accept("?").is_none() {
                return Ok(condition);
            }
            let yes = p.expression()?;
            p.layout.choices.insert(p.place());
            if p.accept(":").is_none() {
                let mut error = p.expected("`:`");
                error.message += "; to choose one of two values, write `condition ? a : b`";
                return Err(error);
            }
            let no = p.expression()?;
            let span = condition.span.to(no.span);
            let depth = condition.depth.max(yes.depth).max(no.depth);
            let (condition, yes, no) = (Box::new(condition), Box::new(yes), Box::new(no));
            node(ExprKind::Choose { condition, yes, no }, span, depth)
        })
    }

    /// A text with values in it, which are added to it like `str(...)` does.
    fn template(&mut self, pieces: Vec<Piece>, span: Span) -> Result<Expr> {
        let mut whole: Option<Expr> = None;
        for piece in pieces {
            let next = match piece {
                Piece::Text(text) if text.is_empty() => continue,
                Piece::Text(text) => Expr { kind: ExprKind::Text(text), span, depth: 0 },
                Piece::Value(tokens) => {
                    let outside =
                        (std::mem::replace(&mut self.tokens, tokens), std::mem::take(&mut self.pos));
                    let value = self.expression()?;
                    if !self.at("}") {
                        return Err(self.expected("`}`"));
                    }
                    (self.tokens, self.pos) = outside;
                    let (span, depth) = (value.span, value.depth);
                    let name = Name { text: "str".into(), span };
                    let call = Call::new(name, vec![value], vec![None]);
                    node(ExprKind::Call(call), span, depth)?
                }
            };
            whole = Some(match whole {
                None => next,
                Some(left) => {
                    let depth = left.depth.max(next.depth);
                    let (left, right) = (Box::new(left), Box::new(next));
                    node(ExprKind::Binary { op: BinaryOp::Add, left, right }, span, depth)?
                }
            });
        }
        Ok(whole.expect("it has a value in it"))
    }

    /// Parses operators that bind more tightly than `minimum`. Equal ones group to the left.
    fn binary(&mut self, minimum: u8) -> Result<Expr> {
        let mut left = self.unary()?;
        loop {
            let TokenKind::Symbol(symbol) = self.peek().kind else { return Ok(left) };
            let Some((op, strength)) = BinaryOp::from_symbol(symbol).filter(|(_, s)| *s > minimum) else {
                return Ok(left);
            };
            self.advance();
            let right = self.binary(strength)?;
            let span = left.span.to(right.span);
            let depth = left.depth.max(right.depth);
            left = node(ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, depth)?;
        }
    }

    fn unary(&mut self) -> Result<Expr> {
        let negate = self.at("-");
        if !negate && !self.at("!") {
            return self.with_fields();
        }
        let start = self.advance().span;
        self.layout.signs.insert(start.start);
        let operand = self.nested(Self::unary)?;
        let (span, depth) = (start.to(operand.span), operand.depth);
        let kind = match operand.kind {
            ExprKind::Number { value, has_point } if negate => ExprKind::Number { value: -value, has_point },
            _ if negate => ExprKind::Negate(Box::new(operand)),
            _ => ExprKind::Not(Box::new(operand)),
        };
        node(kind, span, depth)
    }

    /// A value, and any `[index]`, `.field` or `.function(...)` after it.
    fn with_fields(&mut self) -> Result<Expr> {
        let mut value = self.primary()?;
        loop {
            if self.at("[") {
                value = self.item_of(value)?;
                continue;
            }
            if self.accept(".").is_none() {
                return Ok(value);
            }
            let field = self.field()?;
            if self.at("(") {
                let start = value.span;
                let mut call = self.call(field)?;
                call.args.insert(0, value);
                call.labels.insert(0, None);
                call.is_method = true;
                let depth = call.args.iter().map(|arg| arg.depth).max().unwrap_or(0);
                value = node(ExprKind::Call(call), start.to(self.previous_span()), depth)?;
                continue;
            }
            let (span, depth) = (value.span.to(field.span), value.depth);
            value = node(ExprKind::Field { object: Box::new(value), field }, span, depth)?;
        }
    }

    /// The item of `list` with the number that comes next.
    fn item_of(&mut self, list: Expr) -> Result<Expr> {
        let index = self.index()?;
        let (start, depth) = (list.span, index.depth.max(list.depth));
        let kind = ExprKind::Item { list: Box::new(list), index: Box::new(index) };
        node(kind, start.to(self.previous_span()), depth)
    }

    fn primary(&mut self) -> Result<Expr> {
        let start = self.peek().span;
        let mut depth = 0;
        let kind = match self.peek().kind.clone() {
            TokenKind::Number(value) => {
                let has_point = self.advance().has_point;
                ExprKind::Number { value, has_point }
            }
            TokenKind::Text(value) => {
                self.advance();
                ExprKind::Text(value)
            }
            TokenKind::Template(pieces) => {
                let span = self.advance().span;
                return self.template(pieces, span);
            }
            TokenKind::Identifier(_) if self.at_switch_value() => return self.switch_value(),
            TokenKind::Identifier(text) => {
                let is_typed = self.at_typed_call();
                let span = self.advance().span;
                let types = if is_typed { self.type_args()? } else { Vec::new() };
                if self.at("(") {
                    let call = Call { types, ..self.call(Name { text, span })? };
                    depth = call.args.iter().map(|arg| arg.depth).max().unwrap_or(0);
                    ExprKind::Call(call)
                } else {
                    ExprKind::Variable(text)
                }
            }
            TokenKind::Symbol(word @ ("true" | "false")) => {
                self.advance();
                ExprKind::Bool(word == "true")
            }
            TokenKind::Symbol(word @ ("num" | "str")) => {
                let span = self.advance().span;
                let call = self.call(Name { text: word.into(), span })?;
                depth = call.args.iter().map(|arg| arg.depth).max().unwrap_or(0);
                ExprKind::Call(call)
            }
            TokenKind::Symbol("[") => {
                self.layout.apart.insert(self.place());
                self.advance();
                let items = self.items()?;
                depth = items.iter().map(|item| item.depth).max().unwrap_or(0);
                ExprKind::List(items)
            }
            TokenKind::Symbol("(") => {
                self.layout.apart.insert(self.place());
                self.advance();
                let inner = self.expression()?;
                self.expect(")")?;
                return Ok(inner);
            }
            _ => {
                // For `x = i++;`, the first sign is read as an operator, and so is a second minus.
                let before = [1, 2].into_iter().filter_map(|back| self.pos.checked_sub(back));
                if let Some(sign) = before.into_iter().find_map(|pos| self.double_sign(pos)) {
                    let message = format!(
                        "`{sign}{sign}` has no value; it has to be a statement of its own, as in `i{sign}{sign};`"
                    );
                    return fail(start, message);
                }
                return Err(self.expected("a value"));
            }
        };
        node(kind, start.to(self.previous_span()), depth)
    }

    fn starts_new_line(&self) -> bool {
        self.peek().kind == TokenKind::EndOfFile || self.peek().on_new_line
    }
}

/// Whether another operator fits around an expression.
fn check_depth(depth: usize, span: Span) -> Result<()> {
    if depth >= MAX_EXPR_DEPTH { fail(span, "this expression is too long") } else { Ok(()) }
}

fn node(kind: ExprKind, span: Span, deepest_child: usize) -> Result<Expr> {
    check_depth(deepest_child, span)?;
    Ok(Expr { kind, span, depth: deepest_child + 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fully bracketed form, to make grouping visible.
    fn show(expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number { value, .. } => value.to_string(),
            ExprKind::Text(value) => format!("{value:?}"),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Variable(name) => name.clone(),
            ExprKind::List(items) => format!("[{}]", items.iter().map(show).collect::<Vec<_>>().join(" ")),
            ExprKind::Item { list, index } => format!("{}@{}", show(list), show(index)),
            ExprKind::Field { object, field } => format!("{}.{}", show(object), field.text),
            ExprKind::Call(call) => {
                format!("{}[{}]", call.name.text, call.args.iter().map(show).collect::<Vec<_>>().join(" "))
            }
            ExprKind::Negate(operand) => format!("(neg {})", show(operand)),
            ExprKind::Not(operand) => format!("(not {})", show(operand)),
            ExprKind::Binary { op, left, right } => format!("({op:?} {} {})", show(left), show(right)),
            ExprKind::Default(value, _) => show(value),
            ExprKind::Nothing => "nothing".into(),
            ExprKind::Switch { value, cases, otherwise } => {
                let cases = cases.iter().map(|case| {
                    let values: Vec<String> = case.values.iter().map(show).collect();
                    format!("{}: {}", values.join(" "), show(&case.value))
                });
                let cases: Vec<String> = cases.chain(otherwise.iter().map(|value| show(value))).collect();
                format!("({} -> {})", show(value), cases.join(", "))
            }
            ExprKind::Choose { condition, yes, no } => {
                format!("({} ? {} : {})", show(condition), show(yes), show(no))
            }
        }
    }

    fn expr(source: &str) -> String {
        let items = parse(&format!("x = {source};")).unwrap_or_else(|e| panic!("{source}: {}", e.message));
        let [Item::Statement(statement, _)] = &items[..] else { panic!("expected one statement") };
        let StmtKind::Assign { value, .. } = &statement.kind else { panic!("{source}") };
        show(value)
    }

    fn error(source: &str) -> String {
        parse(source).unwrap_err().message
    }

    #[test]
    fn grouping() {
        assert_eq!(expr("a - b - c"), "(Subtract (Subtract a b) c)");
        assert_eq!(expr("a + b * c - d"), "(Subtract (Add a (Multiply b c)) d)");
        assert_eq!(expr("a || b && c == d < e"), "(Or a (And b (Equal c (Less d e))))");
        assert_eq!(expr("!a && b"), "(And (not a) b)");
        assert_eq!(expr("!!(a || b)"), "(not (not (Or a b)))");
        assert_eq!(expr("a -3"), "(Subtract a 3)");
        assert_eq!(expr("a*-3--b"), "(Subtract (Multiply a -3) (neg b))");
        assert_eq!(expr("-a * b"), "(Multiply (neg a) b)");
        assert_eq!(expr("a > b ? a : b + 1"), "((Greater a b) ? a : (Add b 1))");
        assert_eq!(expr("a ? b ? 1 : 2 : c ? 3 : 4"), "(a ? (b ? 1 : 2) : (c ? 3 : 4))");
        assert_eq!(expr("f(a ? b : c, x: d ? 1 : 2)"), "f[(a ? b : c) (d ? 1 : 2)]");
        assert_eq!(expr(r#""a${b + 1}c${"d"}""#), r#"(Add (Add (Add "a" str[(Add b 1)]) "c") str["d"])"#);
        assert_eq!(expr(r#""${b}""#), "str[b]");
        assert_eq!(expr("f(a, g(), (b))"), "f[a g[] b]");
        assert_eq!(expr("a[b + 1] * c[d[0]]"), "(Multiply a@(Add b 1) c@d@0)");
        assert_eq!(expr("[a, -1, f(b),]"), "[a -1 f[b]]");
        assert_eq!(expr("-a.b.c * d[a.b].c"), "(Multiply (neg a.b.c) d@a.b.c)");
        assert_eq!(expr("f(a).b + (a).b"), "(Add f[a].b a.b)");
        assert_eq!(expr("switch (a) { case 1, b { c } else { 2 } } + 1"), "(Add (a -> 1 b: c, 2) 1)");
        assert_eq!(expr("switch(a)"), "switch[a]");
        assert_eq!(expr("!true || num(a) == 1"), "(Or (not true) (Equal num[a] 1))");
    }

    #[test]
    fn calls_and_parameters() {
        assert!(parse("fn f(num a, str b,) -> num [stdcall] { } f(1, \"x\");").is_ok());
        assert!(error("f(1,);").starts_with("expected a value"));
        assert!(error("f(,1);").starts_with("expected a value"));
        assert!(error("f(1 2);").starts_with("expected `,` or `)`"));
        assert!(error("fn f(a) { }").contains("parameter type"));
        assert!(parse("fn f(bool a) -> str { }").is_ok());
        assert!(parse("fn f() [no_refresh] { } fn g() -> num [no_refresh] { let no_refresh = 1; }").is_ok());
        assert!(error("fn f() [fast] { }").starts_with("expected `stdcall` or `no_refresh`, found `fast`"));
        assert!(error("fn f() [stdcall, no_refresh] { }").starts_with("expected `]`, found `,`"));
        assert!(error("fn f() [stdcall no_refresh] { }").starts_with("expected `]`, found `no_refresh`"));
        assert!(error("fn f() -> { }").starts_with("expected a return type"));
        assert!(error("let num a = 1;").starts_with("expected a variable name"));
        assert!(error("a + 1;").starts_with("expected `=` or `(`"));
        assert!(error(";").starts_with("expected a statement"));
        assert!(error("}").starts_with("expected a statement"));
        assert!(parse("while (a) { for (i = 0; b; i++) { break; } if (c) { continue; } }").is_ok());
        assert!(
            error("for (let i = 0; i < 3; break) { }").starts_with("expected a statement, found `break`")
        );
        assert!(error("while (a) { while (b) { } } break;").starts_with("`break` only works"));
        assert!(error("while (a) { break 2; }").starts_with("expected `;`"));
        let jumps = |count| format!("while (a) {{ {} }}", "if (b) { continue; } ".repeat(count));
        assert!(parse(&jumps(MAX_NESTING - 10)).is_ok());
        assert!(error(&jumps(MAX_NESTING)).contains("nested too deeply"));
        assert!(parse("for (num i = 0; i < 3; i = i + 1) { }").is_ok());
        assert!(parse("for (i = 0; go(); next(i)) { }").is_ok());
        assert!(error("for (i in list) { }").starts_with("write `let` in front of the name"));
        assert!(error("for (let i = 0; i < 3; i + 1) { }").contains("a `for` loop looks like"));
        assert!(error("for (let i = 0, i < 3, i = i + 1) { }").contains("a `for` loop looks like"));
        assert!(error("for (next(); i < 3; i = i + 1) { }").contains("the first part"));
        assert!(error("for (let i = 0; i < 3; let j = 1) { }").contains("the last part"));
        assert!(parse("for (let i = 0; i < 3; i++) { a[i]--; a[0] *= 2; b %= 1 + 2; }").is_ok());
        assert!(error("for (i += 1; i < 3; i++) { }").contains("the first part"));
        assert_eq!(expr("5--3"), "(Subtract 5 -3)");
        assert_eq!(expr("a--b"), "(Subtract a (neg b))");
        assert!(error("++i;").starts_with("write the `++` after the name"));
        assert!(error("x = i++;").starts_with("`++` has no value"));
        assert!(error("x = a[f(i--)];").starts_with("`--` has no value"));
        assert!(error("x = 1 + + 2;").starts_with("expected a value, found `+`"));
        assert!(error("i + + ;").starts_with("expected `=` or `(`, found `+`"));
        assert!(error("i++ + 1;").starts_with("expected `;`, found `+`"));
        assert!(error("i =+ 1;").starts_with("expected a value, found `+`"));
        assert!(error(&format!("x += 1{};", " + 1".repeat(MAX_EXPR_DEPTH))).contains("too long"));
        assert!(error("for (let i = 0; i < 3; i = i + 1) x();").starts_with("expected `{`, found `x`"));
        assert!(parse("num[] a = []; a[1] = 2;").is_ok());
        assert!(error("x = [,];").starts_with("expected a value"));
        assert!(error("x = [1 2];").starts_with("expected `,` or `]`"));
        assert!(error("x = a[];").starts_with("expected a value"));
        assert!(error("a[1];").starts_with("expected `=`"));
        assert!(parse("fn f(num[] a, str b, bool[] c) { }").is_ok());
        assert!(error("fn f(num[1] a) { }").starts_with("expected `]`"));
        assert!(error("fn f(num a[]) { }").starts_with("expected `,` or `)`, found `[`"));
        assert!(error("fn f(num a num b) { }").starts_with("expected `,` or `)`, found `num`"));
        assert!(parse("fn f() -> num[] { } fn g() -> num[][] [no_refresh] { }").is_ok());
    }

    #[test]
    fn structs() {
        assert!(parse("A a; A[] b; num c; keep str d;").is_ok());
        assert!(error("let a;").contains("type of `a`"));
        assert!(parse("struct A { num x; str y; } struct B { A a; bool b; }").is_ok());
        assert!(
            parse(
                "A a = A(1); A[] b = [a]; a.x = 1; a.b.x += 2; b[0].x++; b[0] = a; fn f(A a, A b) -> A { }"
            )
            .is_ok()
        );
        assert!(error("struct A { }").contains("at least one field"));
        assert!(error("struct A { num x").starts_with("expected `;`"));
        assert!(error("struct A { num x;").contains("never closed"));
        assert!(error("struct A { num x; };").contains("no `;` after"));
        assert!(error("struct A { num x, num y; }").starts_with("expected `;`, found `,`"));
        assert!(parse("struct A { num x = 1; } struct B { A a = A(2); str s = \"\"; }").is_ok());
        assert!(error("struct A { num x =; }").starts_with("expected a value"));
        assert!(parse("a = A(1, y: 2, z: A(x: 3)); f(x: 1);").is_ok());
        assert!(error("a = A(1: 2);").starts_with("expected the name of a field or parameter, found `1`"));
        assert!(error("a = A(x: );").starts_with("expected a value"));
        assert!(error("a = A(x: y: 1);").starts_with("expected `,` or `)`, found `:`"));
        assert!(error("on received(x: \"a\") { }").contains("does not take names"));
        assert!(parse("struct A { num[] x; B[] y = []; }").is_ok());
        assert!(error("struct A { num[ x; }").starts_with("expected `]`"));
        assert!(error("struct A { x; }").starts_with("expected the name of the field, found `;`"));
        assert!(error("on started { struct A { num x; } }").contains("at the top level"));
        assert!(parse("a.b(1); a[0].b.c(); a().b().c(x.d(2)); x = a.b(1).c + \"a\".length();").is_ok());
        assert!(error("a().b;").starts_with("expected `(`, found `;`"));
        assert!(error("a.b(1) = 2;").starts_with("expected `;`"));
        assert!(parse("fn f(ref num a, ref A b, ref ref, ref c) { } ref = 1; fn ref(num ref) { }").is_ok());
        assert!(error("fn f(ref num[] a) { }").contains("no `ref` for lists"));
        assert!(error("fn f(ref A[] a) { }").contains("no `ref` for lists"));
        assert!(
            parse("x = a.b[1].c + a.b.c[d.e[0]]; a.b[1] = 2; a.b.c[1].d.e += 2; a.b[0].c(); a.b.c();")
                .is_ok()
        );
        // For the letters of texts.
        assert!(parse("x = a[0].b[1] + a[0][1].b.c[1] + a[0][1][2] + \"a\"[0];").is_ok());
        // For lists in the items of lists.
        assert!(parse("a[0].b[1] = 2; a.b[0].c.d[1].e++;").is_ok());
        for nested in ["a[0][1].b[2] = 2;", "a[0].b[1][2] = 2;", "a[0][1][2] = 2;"] {
            assert!(error(nested).contains("cannot have lists in them"), "{nested}");
        }
        assert!(error("x = a.;").starts_with("expected the name of a field"));
        assert!(error("a.x;").starts_with("expected `=`, found `;`"));
        assert!(parse("fn f(A[] a, B b) { }").is_ok());
        assert!(parse("fn f() -> A[] { }").is_ok());
        assert!(
            parse("A[][] a = [[b]]; a[0][1].x = 1; a[0][1]++; x = a[0][1].x + f()[0] + [1, 2][a[0][1]];")
                .is_ok()
        );
        for three in ["a[0][1][2] = 1;", "num[][][] a = [];"] {
            assert!(error(three).contains("those cannot have lists in them"), "{three}");
        }
        assert!(error("a\nb = 1;").starts_with("expected `=` or `(`, found `b`"));
    }

    #[test]
    fn words_that_are_not_keywords() {
        assert!(parse("repeat (3) { break; } forever { continue; } repeat ((1 + 2) * 3) { }").is_ok());
        assert!(
            parse("repeat(3); repeat (3).x(); repeat = 1; forever(); forever++; let forever = repeat;")
                .is_ok()
        );
        assert!(error("repeat (3) x();").starts_with("expected `{`, found `x`"));
        assert!(
            parse("for (let a in b) { } for (num a in b) { } for (A a in b) { } for (A[] a in f()) { }")
                .is_ok()
        );
        assert!(parse("for (in = 0; in < 3; in++) { } for (num in = 0; in < 3; in++) { }").is_ok());
        assert!(
            parse("const A = 1; const num B = 2; const C c = C(1); const = 3; const++; const(1);").is_ok()
        );
        assert!(error("const a;").starts_with("expected `=`"));
        assert!(parse("enum A { b, c } enum B { d, } enum = 1; let case = 1; case++;").is_ok());
        assert!(error("enum A { }").contains("at least one value"));
        assert!(error("enum A { b = 1 }").contains("use `const`"));
        assert!(error("enum A { b c }").starts_with("expected `,` or `}`"));
        assert!(error("enum A { b };").contains("no `;` after"));
        assert!(error("on started { enum A { b } }").contains("at the top level"));
        assert!(parse("switch (a) { case 1 { } case 2, b + 1 { } else { } } switch(1); switch = 1;").is_ok());
        assert!(error("switch (a) { case 1: }").contains("needs no `break`"));
        assert!(error("switch (a) { case 1 { } default { } }").contains("write `else { }`"));
        assert!(error("switch (a) { else { } case 1 { } }").contains("has to come last"));
        assert!(error("switch (a) { }").contains("at least one `case`"));
        assert!(error("switch (a) { x = 1; }").starts_with("expected `case 1 { }`, found `x`"));
        assert!(error("switch (a) { case 1 { }").contains("never closed"));
        assert!(error("switch (a) { case 1 { break; } }").contains("only works inside a loop"));
        let cases = |count| format!("switch (a) {{ {} }}", "case 1 { }".repeat(count));
        assert!(parse(&cases(MAX_NESTING - 10)).is_ok());
        assert!(error(&cases(MAX_NESTING + 10)).contains("nested too deeply"));
        assert!(parse("fn f(num a = 1, str b = \"\") { }").is_ok());
        assert!(error("on received(\"a\", num b = 1) { }").contains("every `send` has to bring"));
    }

    #[test]
    fn deep_input_is_an_error_not_a_crash() {
        crate::with_large_stack(check_deep_input);
    }

    fn check_deep_input() {
        let deep = 100_000;
        assert!(error(&format!("x = {}1;", "(".repeat(deep))).contains("nested too deeply"));
        assert!(error(&format!("x = {}1;", "!".repeat(deep))).contains("nested too deeply"));
        assert!(error(&format!("x = {}1;", "[".repeat(deep))).contains("nested too deeply"));
        assert!(error(&format!("x = {}1;", "a[".repeat(deep))).contains("nested too deeply"));
        assert!(error(&"if (a) {".repeat(deep)).contains("nested too deeply"));
        assert!(error(&"if (a) { } else ".repeat(deep)).contains("nested too deeply"));
        assert!(error(&format!("x = 1{};", "+1".repeat(deep))).contains("too long"));
        assert!(error(&format!("x = a{};", ".b".repeat(deep))).contains("too long"));
        assert!(parse(&format!("x = 1{};", "+1".repeat(2900))).is_ok());
    }

    #[test]
    fn the_library_parses() {
        parse(crate::LIBRARY).unwrap_or_else(|e| panic!("{}", e.render("library.spc", crate::LIBRARY)));
    }
}

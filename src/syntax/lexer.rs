use unicode_ident::{is_xid_continue, is_xid_start};

use super::token::{KEYWORDS, Piece, SYMBOLS, Token, TokenKind};
use crate::diagnostics::{Result, Span, fail};

/// Splits source text into tokens. The last token is always `EndOfFile`.
pub fn tokenize(source: &str) -> Result<Vec<Token>> {
    let mut lexer = Lexer { source, pos: 0, nesting: 0 };
    let mut tokens = Vec::new();
    lexer.accept("\u{feff}");
    loop {
        tokens.push(lexer.token()?);
        if tokens.last().is_some_and(|token| token.kind == TokenKind::EndOfFile) {
            return Ok(tokens);
        }
    }
}

struct Lexer<'a> {
    source: &'a str,
    pos: usize,
    /// How many texts with values in them this is inside of.
    nesting: usize,
}

impl<'a> Lexer<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn span_from(&self, start: usize) -> Span {
        Span { start, end: self.pos }
    }

    fn accept(&mut self, text: &str) -> bool {
        let found = self.rest().starts_with(text);
        if found {
            self.pos += text.len();
        }
        found
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        let taken = &rest[..rest.find(|c| !accept(c)).unwrap_or(rest.len())];
        self.pos += taken.len();
        taken
    }

    /// Skips spaces and comments.
    fn skip_blank(&mut self) -> Result<()> {
        loop {
            self.take_while(|c| c.is_ascii_whitespace() || c == '\u{b}');
            let start = self.pos;
            if self.accept("/*") {
                let Some(length) = self.rest().find("*/") else {
                    return fail(self.span_from(start), "this comment is missing its closing `*/`");
                };
                self.pos += length + 2;
            } else if self.accept("//") {
                self.take_while(|c| !matches!(c, '\n' | '\r'));
            } else {
                return Ok(());
            }
        }
    }

    fn token(&mut self) -> Result<Token> {
        let previous_end = self.pos;
        self.skip_blank()?;
        let start = self.pos;
        let on_new_line = self.source[previous_end..start].contains('\n');
        let kind = self.next_kind()?;
        let has_point = matches!(kind, TokenKind::Number(_)) && self.source[start..self.pos].contains('.');
        Ok(Token { kind, span: self.span_from(start), on_new_line, has_point })
    }

    fn next_kind(&mut self) -> Result<TokenKind> {
        let mut chars = self.rest().chars();
        let Some(first) = chars.next() else { return Ok(TokenKind::EndOfFile) };
        let second_is_digit = chars.next().is_some_and(|c| c.is_ascii_digit());

        if first.is_ascii_digit() || (first == '.' && second_is_digit) {
            return self.number();
        }
        if first == '"' {
            return self.text();
        }
        if is_xid_start(first) || first == '_' {
            let word = self.take_while(|c| is_xid_continue(c) && !is_accent(c));
            let start = self.pos;
            if let Some(accent) = self.rest().chars().next().filter(|c| is_accent(*c)) {
                self.pos += accent.len_utf8();
                let message = "the accent on this letter is a character of its own, so the name would look like \
                               another one without being the same; type the letter again";
                return fail(self.span_from(start), message);
            }
            let keyword = KEYWORDS.iter().find(|keyword| **keyword == word);
            return Ok(keyword.map_or_else(|| TokenKind::Identifier(word.into()), |k| TokenKind::Symbol(k)));
        }
        if let Some(symbol) = SYMBOLS.iter().find(|symbol| self.rest().starts_with(**symbol)) {
            self.pos += symbol.len();
            return Ok(TokenKind::Symbol(symbol));
        }
        let start = self.pos;
        self.pos += first.len_utf8();
        let code = u32::from(first);
        let message = if first == NOT_UTF8 {
            NOT_UTF8_MESSAGE.into()
        } else if first.is_whitespace()
            || first.is_control()
            || matches!(code, 0x200B..=0x200F | 0x2060 | 0xFEFF)
        {
            format!(
                "unknown invisible character U+{code:04X}; delete it, and use an ordinary space if needed"
            )
        } else {
            format!("unknown character `{first}`")
        };
        fail(self.span_from(start), message)
    }

    fn number(&mut self) -> Result<TokenKind> {
        let start = self.pos;
        if self.accept("0x") || self.accept("0X") {
            let digits = self.digits(16)?;
            if digits.is_empty() {
                let message =
                    "`0x` needs digits after it, which go from 0 to 9 and from a to f, as in `0xff`";
                return fail(self.span_from(start), message);
            }
            let value = digits.chars().filter_map(|c| c.to_digit(16));
            let value = value.fold(0.0, |value, digit| value * 16.0 + f64::from(digit));
            return self.finite(start, value);
        }
        self.digits(10)?;
        // `0..10` are two numbers.
        if !self.rest().starts_with("..") && self.accept(".") {
            self.digits(10)?;
            if self.rest().starts_with('.') && !self.rest().starts_with("..") {
                self.take_while(|c| c.is_ascii_digit() || c == '.');
                return fail(self.span_from(start), "a number cannot have more than one `.`");
            }
        }
        if let Some(exponent) = self.rest().strip_prefix(['e', 'E'])
            && exponent.strip_prefix(['+', '-']).unwrap_or(exponent).starts_with(|c: char| c.is_ascii_digit())
        {
            self.pos += 2;
            self.take_while(|c| c.is_ascii_digit());
        }
        let text = self.source[start..self.pos].replace('_', "");
        self.finite(start, text.parse().expect("digits with at most one dot and an exponent are a number"))
    }

    fn finite(&self, start: usize, value: f64) -> Result<TokenKind> {
        if value.is_infinite() {
            return fail(self.span_from(start), "this number is too large");
        }
        Ok(TokenKind::Number(value))
    }

    /// The digits that come next, which can have a `_` between two of them.
    fn digits(&mut self, base: u32) -> Result<&'a str> {
        let start = self.pos;
        let digits = self.take_while(|c| c.is_digit(base) || c == '_');
        if digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
            return fail(
                self.span_from(start),
                "a `_` in a number goes between two of its digits, as in `1_000`",
            );
        }
        Ok(digits)
    }

    fn text(&mut self) -> Result<TokenKind> {
        let open = self.pos;
        self.pos += 1;
        let mut value = String::new();
        let mut pieces = Vec::new();
        loop {
            value += self.take_while(|c| !matches!(c, '"' | '\\' | '\n' | '$') && is_allowed_in_text(c));
            if self.accept("\"") {
                if pieces.is_empty() {
                    return Ok(TokenKind::Text(value));
                }
                pieces.push(Piece::Text(value));
                return Ok(TokenKind::Template(pieces));
            }
            let start = self.pos;
            if self.accept("${") {
                pieces.push(Piece::Text(std::mem::take(&mut value)));
                pieces.push(Piece::Value(self.value_in_text(self.span_from(start))?));
                continue;
            }
            if self.accept("$") {
                value.push('$');
                continue;
            }
            if let Some(c) = self.rest().chars().next().filter(|c| !is_allowed_in_text(*c)) {
                self.pos += c.len_utf8();
                let message = if c == NOT_UTF8 { NOT_UTF8_MESSAGE } else { CONTROL_CHARACTER_MESSAGE };
                return fail(self.span_from(start), message);
            }
            if self.rest().starts_with('\\') && !self.rest()[1..].trim_start_matches('\r').is_empty() {
                value.push(self.escape()?);
            } else {
                let line = self.source[open..self.pos].trim_end();
                return fail(Span { start: open, end: open + line.len() }, MISSING_QUOTE);
            }
        }
    }

    /// The tokens after `${`, which is at `open`, up to its `}`.
    fn value_in_text(&mut self, open: Span) -> Result<Vec<Token>> {
        let unclosed = || {
            fail(open, "this `${` is missing its closing `}`; for the characters themselves, write `\\${`")
        };
        if self.nesting == MAX_NESTED_TEXTS {
            return fail(open, "this is nested too deeply");
        }
        self.nesting += 1;
        let mut tokens = Vec::new();
        let mut inside = 0;
        loop {
            let token = match self.token() {
                // The quote of the text itself looks like the start of another one.
                Err(error) if error.message == MISSING_QUOTE => return unclosed(),
                token => token?,
            };
            if token.on_new_line || token.kind == TokenKind::EndOfFile {
                return unclosed();
            }
            let is_end = token.kind == TokenKind::Symbol("}") && inside == 0;
            match token.kind {
                TokenKind::Symbol("{") => inside += 1,
                TokenKind::Symbol("}") if !is_end => inside -= 1,
                _ => {}
            }
            tokens.push(token);
            if is_end {
                self.nesting -= 1;
                return Ok(tokens);
            }
        }
    }

    fn escape(&mut self) -> Result<char> {
        let start = self.pos;
        self.pos += 1;
        let letter = self.rest().chars().next().expect("the caller checked for a character");
        self.pos += letter.len_utf8();
        let value = match letter {
            '"' | '\\' | '/' | '$' => Some(letter),
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            'u' => self.unicode_escape(),
            _ => None,
        };
        match value {
            Some(c) if !is_allowed_in_text(c) => fail(self.span_from(start), CONTROL_CHARACTER_MESSAGE),
            Some(c) => Ok(c),
            None => fail(self.span_from(start), "unknown escape sequence"),
        }
    }

    /// The part after `\u`: four hex digits, or a surrogate pair written as two escapes.
    fn unicode_escape(&mut self) -> Option<char> {
        let first = self.hex4()?;
        if !(0xD800..0xDC00).contains(&first) {
            return char::from_u32(first);
        }
        if !self.accept("\\u") {
            return None;
        }
        let second = self.hex4()?;
        if !(0xDC00..0xE000).contains(&second) {
            return None;
        }
        char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))
    }

    fn hex4(&mut self) -> Option<u32> {
        let digits = self.rest().get(..4)?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        self.pos += 4;
        u32::from_str_radix(digits, 16).ok()
    }
}

/// Whether this goes on top of the letter before it. Most letters with an accent are also a single character, which looks
/// the same and is what keyboards type.
fn is_accent(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

const MAX_NESTED_TEXTS: usize = 20;
const MISSING_QUOTE: &str = "string is missing its closing `\"`";
const CONTROL_CHARACTER_MESSAGE: &str = "text cannot contain this control character";
const NOT_UTF8_MESSAGE: &str = "this character cannot be read; save the file as UTF-8";

/// Stands for bytes that are not UTF-8. It is never valid in a script, except in a comment.
const NOT_UTF8: char = '\u{ffff}';

/// Reads a script file. Errors about its encoding come later, from `tokenize`, which knows where they matter.
pub fn decode(bytes: &[u8]) -> String {
    let mut source = String::new();
    for chunk in bytes.utf8_chunks() {
        source += chunk.valid();
        if !chunk.invalid().is_empty() {
            source.push(NOT_UTF8);
        }
    }
    source
}

/// The Scratch editor handles blocks as XML, which has no way to write the other control characters.
fn is_allowed_in_text(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r')
        || !(c.is_ascii_control() && c != '\u{7f}' || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        tokenize(source).unwrap().into_iter().map(|t| t.kind).collect()
    }

    fn message(source: &str) -> String {
        tokenize(source).unwrap_err().message
    }

    #[test]
    fn operators_split_without_spaces() {
        use TokenKind::{EndOfFile, Identifier, Number, Symbol};
        let a = || Identifier("a".into());
        assert_eq!(
            kinds("a<=-1 a=!a"),
            [a(), Symbol("<="), Symbol("-"), Number(1.0), a(), Symbol("="), Symbol("!"), a(), EndOfFile]
        );
        assert_eq!(kinds("a//b\n//c"), [a(), EndOfFile]);
        assert_eq!(kinds("a/* b // */a/***//*\n/* */"), [a(), a(), EndOfFile]);
        assert!(message("a /* b").contains("missing its closing `*/`"));
        assert!(message("/*/").contains("missing its closing `*/`"));
    }

    #[test]
    fn names() {
        for name in ["größe", "Ärger", "счёт", "点数", "संख्या", "_é1"] {
            assert_eq!(kinds(name), [TokenKind::Identifier(name.into()), TokenKind::EndOfFile]);
        }
        assert!(message("gro\u{308}ße").contains("type the letter again"));
        assert!(message("\u{308}").contains("unknown character"));
        assert!(message("a🐱").contains("unknown character `🐱`"));
    }

    #[test]
    fn numbers() {
        assert_eq!(
            kinds("1. .5 007"),
            [TokenKind::Number(1.0), TokenKind::Number(0.5), TokenKind::Number(7.0), TokenKind::EndOfFile]
        );
        assert_eq!(
            kinds("1e5 2.5E-3 .5e+1"),
            [1e5, 0.0025, 5.0]
                .map(TokenKind::Number)
                .into_iter()
                .chain([TokenKind::EndOfFile])
                .collect::<Vec<_>>()
        );
        assert_eq!(kinds("0xFf 0X1_0 1_000.2_5"), {
            let numbers = [255.0, 16.0, 1000.25].map(TokenKind::Number).into_iter();
            numbers.chain([TokenKind::EndOfFile]).collect::<Vec<_>>()
        });
        for (range, first, last) in [("0..10", 0.0, 10.0), ("1.5...5", 1.5, 0.5), ("0x1..1_0", 1.0, 10.0)] {
            let (first, last) = (TokenKind::Number(first), TokenKind::Number(last));
            assert_eq!(kinds(range), [first, TokenKind::Symbol(".."), last, TokenKind::EndOfFile], "{range}");
        }
        for wrong in ["1_", "1__0", "0x_1", "1_.5", "1._5"] {
            assert!(message(wrong).contains("between two of its digits"), "{wrong}");
        }
        let letter = || TokenKind::Identifier("e".into());
        assert_eq!(kinds("1e")[1], letter());
        assert_eq!(kinds("1e+")[1], letter());
        assert!(message("1e999").contains("too large"));
        assert!(message("1.2.3").contains("more than one"));
        assert!(message(&"9".repeat(400)).contains("too large"));
        assert!(message("a @ b").contains("unknown character `@`"));
        let name = || TokenKind::Identifier("a".into());
        assert_eq!(kinds("a.a"), [name(), TokenKind::Symbol("."), name(), TokenKind::EndOfFile]);
        assert_eq!(kinds(&decode(b"1 // caf\xe9\n")), [TokenKind::Number(1.0), TokenKind::EndOfFile]);
        for bad in [&b"caf\xe9"[..], b"\"caf\xe9\""] {
            assert!(message(&decode(bad)).contains("UTF-8"));
        }
        assert!(message("num\u{a0}a").contains("invisible character U+00A0"));
        assert_eq!(kinds("\u{feff}//x\r1"), [TokenKind::Number(1.0), TokenKind::EndOfFile]);
    }

    #[test]
    fn values_in_texts() {
        let TokenKind::Template(pieces) = &kinds(r#""a${b + "}${c}"}$""#)[0] else {
            panic!("it has a value")
        };
        let [Piece::Text(before), Piece::Value(value), Piece::Text(after)] = &pieces[..] else {
            panic!("{pieces:?}")
        };
        assert_eq!((before.as_str(), after.as_str()), ("a", "$"));
        assert_eq!(value.len(), 4);
        assert_eq!(value[0].span, Span { start: 4, end: 5 });
        for bad in [r#""${a""#, r#""${a"#, "\"${a\n}\"", r#""${{a}""#, r#""${a // }""#] {
            assert!(message(bad).contains("missing its closing `}`"), "{bad}: {}", message(bad));
        }
        assert!(message(&"\"${".repeat(100)).contains("nested too deeply"));
    }

    #[test]
    fn text_escapes() {
        assert_eq!(
            kinds(r#""a\"\\\/\n\u00e9\ud83d\ude00 é""#)[0],
            TokenKind::Text("a\"\\/\né\u{1f600} é".into())
        );
        assert_eq!(kinds(r#""$5 \${a}""#)[0], TokenKind::Text("$5 ${a}".into()));
        for bad in [r#""\q""#, r#""\u12""#, r#""\ud83d""#, r#""\ud83dA""#, r#""\u12é4""#, "\"\\é\""] {
            assert_eq!(message(bad), "unknown escape sequence", "{bad}");
        }
        for bad in [r#""\u0000""#, "\"\u{1}\"", r#""\uffff""#] {
            assert!(message(bad).contains("control character"), "{bad:?}");
        }
        for bad in ["\"", "\"abc", "\"abc\\", "\"abc\\\"", "\"a\nb\"", "\"abc\r\n"] {
            assert!(message(bad).contains("closing"), "{bad:?}");
        }
    }
}

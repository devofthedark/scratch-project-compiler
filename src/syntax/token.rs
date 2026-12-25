use std::fmt;

use crate::diagnostics::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Number(f64),
    Text(String),
    /// Keywords, operators and punctuation, which are fully described by their spelling.
    Symbol(&'static str),
    EndOfFile,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// Whether a line break separates this token from the one before it.
    pub on_new_line: bool,
    /// Whether this is a number that is written with a `.`, as in `1.0`.
    pub has_point: bool,
}

pub const KEYWORDS: [&str; 17] = [
    "if", "else", "while", "for", "break", "continue", "let", "num", "str", "bool", "true", "false", "fn",
    "on", "return", "stdcall", "struct",
];

/// Longer spellings come first, so that `<=` is not read as `<` and `=`. `--` is not here, because `5--3` is 5 minus -3.
pub const SYMBOLS: [&str; 31] = [
    "+=", "-=", "*=", "/=", "%=", "==", "!=", ">=", "<=", "->", "&&", "||", "+", "-", "*", "/", "%", "=",
    ">", "<", "!", "(", ")", "{", "}", "[", "]", ";", ",", ".", ":",
];

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Identifier(name) => write!(f, "`{name}`"),
            TokenKind::Number(value) => write!(f, "`{value}`"),
            TokenKind::Text(_) => write!(f, "a string"),
            TokenKind::Symbol(symbol) => write!(f, "`{symbol}`"),
            TokenKind::EndOfFile => write!(f, "the end of the file"),
        }
    }
}

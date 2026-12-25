use std::fmt;

use crate::diagnostics::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Number(f64),
    Text(String),
    /// Text with values in it, as in `"Score: ${score}"`.
    Template(Vec<Piece>),
    /// Keywords, operators and punctuation, which are fully described by their spelling.
    Symbol(&'static str),
    EndOfFile,
}

/// A part of a text with values in it.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Text(String),
    /// What is between `${` and `}`. The last token is the `}`.
    Value(Vec<Token>),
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
pub const SYMBOLS: [&str; 33] = [
    "+=", "-=", "*=", "/=", "%=", "==", "!=", ">=", "<=", "->", "&&", "||", "..", "+", "-", "*", "/", "%",
    "=", ">", "<", "!", "(", ")", "{", "}", "[", "]", ";", ",", ".", ":", "?",
];

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Identifier(name) => write!(f, "`{name}`"),
            TokenKind::Number(value) => write!(f, "`{value}`"),
            TokenKind::Text(_) | TokenKind::Template(_) => write!(f, "a string"),
            TokenKind::Symbol(symbol) => write!(f, "`{symbol}`"),
            TokenKind::EndOfFile => write!(f, "the end of the file"),
        }
    }
}

impl Token {
    /// Moves the token this far away from the start.
    pub fn shift(&mut self, distance: usize) {
        self.span = self.span.shifted(distance);
        if let TokenKind::Template(pieces) = &mut self.kind {
            for piece in pieces {
                if let Piece::Value(tokens) = piece {
                    tokens.iter_mut().for_each(|token| token.shift(distance));
                }
            }
        }
    }
}

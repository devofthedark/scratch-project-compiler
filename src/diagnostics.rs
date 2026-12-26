//! Errors that point at a place in the source.

/// A byte range in a source file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn to(self, end: Span) -> Span {
        Span { start: self.start, end: end.end }
    }

    /// The same length, this far away from the start.
    pub fn shifted(self, distance: usize) -> Span {
        Span { start: self.start + distance, end: self.end + distance }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub span: Span,
    pub message: String,
}

pub type Result<T> = std::result::Result<T, Diagnostic>;

/// Shorthand for the `Err` of a [`Diagnostic`].
pub fn fail<T>(span: Span, message: impl Into<String>) -> Result<T> {
    Err(Diagnostic { span, message: message.into() })
}

impl Diagnostic {
    /// One-based line and column. Columns count characters, not bytes.
    pub fn position(&self, source: &str) -> (usize, usize) {
        let before = &source[..self.span.start];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        (before.matches('\n').count() + 1, before[line_start..].chars().count() + 1)
    }

    /// The full message: location, source line, and a marker under the problem.
    pub fn render(&self, file: &str, source: &str) -> String {
        let (line, column) = self.position(source);
        let text = source.split('\n').nth(line - 1).unwrap_or("").trim_end_matches('\r');
        let marked = source[self.span.start..self.span.end].split('\n').next().unwrap_or("");
        // Tabs are kept so that the marker lines up however wide the terminal draws them.
        let indent: String =
            text.chars().take(column - 1).map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
        let marker = "^".repeat(marked.trim_end().chars().count().max(1));
        let gutter = " ".repeat(line.to_string().len());
        format!(
            "{file}:{line}:{column}: {}\n{gutter} |\n{line} | {text}\n{gutter} | {indent}{marker}",
            self.message
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_the_problem() {
        let source = "num é = 1;\n\tb = \"é\" x;\r\n";
        let start = source.find('x').unwrap();
        let error = Diagnostic { span: Span { start, end: start + 1 }, message: "bad".into() };
        assert_eq!(
            error.render("a.spc", source),
            "a.spc:2:10: bad\n  |\n2 | \tb = \"é\" x;\n  | \t        ^"
        );
    }

    #[test]
    fn works_at_the_end_of_the_file() {
        let error = Diagnostic { span: Span { start: 3, end: 3 }, message: "bad".into() };
        assert_eq!(error.render("a", "abc"), "a:1:4: bad\n  |\n1 | abc\n  |    ^");
    }
}

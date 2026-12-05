//! A hand-written lexer for Phalcon Volt templates.
//!
//! Volt files are HTML with three kinds of code regions:
//! `{% tag %}`, `{{ expression }}` and `{# comment #}`. The lexer produces
//! syntax-highlighting tokens plus the facts the checks and structure view
//! need, without a parser generator.

use std::ops::Range;

use openidea_plugin::syntax::{Highlight, Token};

pub const OPEN_TAG: &str = "{%";
pub const CLOSE_TAG: &str = "%}";
pub const OPEN_EXPR: &str = "{{";
pub const CLOSE_EXPR: &str = "}}";
pub const OPEN_COMMENT: &str = "{#";
pub const CLOSE_COMMENT: &str = "#}";

/// Tags whose body is terminated by a matching `{% endname %}`.
pub const PAIRED: &[&str] = &[
    "autoescape",
    "block",
    "cache",
    "for",
    "if",
    "macro",
    "raw",
    "switch",
    "verbatim",
];

/// Keywords that may appear inside expressions.
pub const EXPR_KEYWORDS: &[&str] = &["and", "in", "is", "not", "or", "with"];

pub const CONSTANTS: &[&str] = &["true", "false", "null", "TRUE", "FALSE", "NULL"];

/// All tags understood by this plugin. Custom Volt extensions may add more,
/// so unknown tags are reported as hints rather than errors.
pub const KNOWN_TAGS: &[&str] = &[
    "autoescape",
    "block",
    "break",
    "cache",
    "case",
    "continue",
    "default",
    "do",
    "else",
    "elsefor",
    "elseif",
    "endautoescape",
    "endblock",
    "endcache",
    "endfor",
    "endif",
    "endmacro",
    "endraw",
    "endswitch",
    "endverbatim",
    "extends",
    "for",
    "if",
    "include",
    "macro",
    "raw",
    "return",
    "set",
    "switch",
    "verbatim",
];

pub fn is_paired_tag(name: &str) -> bool {
    PAIRED.contains(&name)
}

/// `endif` -> `if`, `endfor` -> `for`; `None` for non-end tags.
pub fn paired_base(end_tag: &str) -> Option<&str> {
    let base = end_tag.strip_prefix("end")?;
    is_paired_tag(base).then_some(base)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// Lower-case tag name.
    pub name: String,
    pub name_range: Range<usize>,
    /// The identifier after `block` or `macro`.
    pub argument: Option<Range<usize>>,
    /// From `{%` through `%}` (or the end of the file when unterminated).
    pub range: Range<usize>,
    pub paired: bool,
}

#[derive(Debug, Default)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub tags: Vec<Tag>,
    /// `{% … %}` and `{{ … }}` regions, used by the bracket check.
    pub code_ranges: Vec<Range<usize>>,
    pub comments: Vec<Range<usize>>,
    /// Opening delimiters (`{%`, `{{`, `{#`) that never found their closer.
    pub unterminated: Vec<Range<usize>>,
    /// String literals whose closing quote is missing.
    pub unterminated_strings: Vec<Range<usize>>,
}

pub fn lex(text: &str) -> Lexed {
    let mut lexer = Lexer {
        text,
        bytes: text.as_bytes(),
        out: Lexed::default(),
    };
    lexer.html(0);
    lexer.out
}

struct Lexer<'a> {
    text: &'a str,
    bytes: &'a [u8],
    out: Lexed,
}

impl Lexer<'_> {
    fn at(&self, i: usize, s: &str) -> bool {
        i <= self.bytes.len() && self.bytes[i..].starts_with(s.as_bytes())
    }

    fn char_len(&self, i: usize) -> usize {
        self.text[i..].chars().next().map_or(1, char::len_utf8)
    }

    fn push(&mut self, range: Range<usize>, kind: Highlight) {
        if range.start < range.end
            && self.text.is_char_boundary(range.start)
            && self.text.is_char_boundary(range.end)
        {
            self.out.tokens.push(Token { range, kind });
        }
    }

    fn find(&self, from: usize, needle: &str) -> Option<usize> {
        self.text.get(from..)?.find(needle).map(|at| from + at)
    }

    // --- HTML -----------------------------------------------------------------

    fn html(&mut self, mut i: usize) {
        while i < self.bytes.len() {
            if self.at(i, OPEN_COMMENT) {
                i = self.comment(i);
            } else if self.at(i, OPEN_TAG) {
                i = self.code(i, true);
            } else if self.at(i, OPEN_EXPR) {
                i = self.code(i, false);
            } else if self.at(i, "<!--") {
                let end = self.find(i + 4, "-->").map_or(self.bytes.len(), |e| e + 3);
                self.push(i..end, Highlight::Comment);
                self.out.comments.push(i..end);
                i = end;
            } else if self.bytes[i] == b'<' && self.starts_html_markup(i) {
                i = self.element(i);
            } else {
                i += self.char_len(i);
            }
        }
    }

    fn starts_html_markup(&self, i: usize) -> bool {
        match self.bytes.get(i + 1) {
            Some(b'/') => self
                .bytes
                .get(i + 2)
                .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'>' || *b == b'!'),
            Some(b'!') | Some(b'?') => true,
            Some(b) => b.is_ascii_alphabetic(),
            None => false,
        }
    }

    /// `<tag attr="value">`, including Volt code in attribute values.
    fn element(&mut self, start: usize) -> usize {
        let mut i = start + 1;
        if self.bytes.get(i) == Some(&b'/') {
            i += 1;
        }

        if self.bytes.get(i) == Some(&b'!') || self.bytes.get(i) == Some(&b'?') {
            // <!DOCTYPE html>, <![CDATA[…]]>, processing instructions.
            while i < self.bytes.len() && self.bytes[i] != b'>' {
                i += self.char_len(i);
            }
            if i < self.bytes.len() {
                i += 1;
            }
            self.push(start..i, Highlight::Tag);
            return i;
        }

        let name_start = i;
        while i < self.bytes.len()
            && (self.bytes[i].is_ascii_alphanumeric()
                || matches!(self.bytes[i], b'-' | b'_' | b':' | b'.'))
        {
            i += 1;
        }
        if i == name_start {
            // `<` followed by something we do not understand; do not loop.
            self.push(start..start + 1, Highlight::Punctuation);
            return start + 1;
        }
        self.push(start..i, Highlight::Tag);

        while i < self.bytes.len() {
            if self.at(i, OPEN_COMMENT) {
                i = self.comment(i);
            } else if self.at(i, OPEN_TAG) {
                i = self.code(i, true);
            } else if self.at(i, OPEN_EXPR) {
                i = self.code(i, false);
            } else {
                let b = self.bytes[i];
                if b == b'>' {
                    self.push(i..i + 1, Highlight::Tag);
                    return i + 1;
                }
                if self.at(i, "/>") {
                    self.push(i..i + 2, Highlight::Tag);
                    return i + 2;
                }
                if b == b'"' || b == b'\'' {
                    i = self.attribute_value(i);
                } else if b.is_ascii_whitespace() || b == b'=' {
                    i += 1;
                } else if b == b'<' {
                    return i;
                } else {
                    let attr_start = i;
                    while i < self.bytes.len() {
                        let c = self.bytes[i];
                        if c.is_ascii_whitespace()
                            || matches!(c, b'=' | b'>' | b'/' | b'"' | b'\'' | b'{' | b'<')
                        {
                            break;
                        }
                        i += self.char_len(i);
                    }
                    if i == attr_start {
                        i += self.char_len(i);
                    } else {
                        self.push(attr_start..i, Highlight::Attribute);
                    }
                }
            }
        }

        // A self-closing element often ends with `/>`; an unclosed one simply
        // ends at EOF. No diagnostic: HTML may be intentionally partial.
        i
    }

    fn attribute_value(&mut self, start: usize) -> usize {
        let quote = self.bytes[start];
        let mut segment = start;
        let mut i = start + 1;

        while i < self.bytes.len() {
            if self.bytes[i] == quote {
                self.push(segment..i + 1, Highlight::String);
                return i + 1;
            }
            if self.at(i, OPEN_COMMENT) || self.at(i, OPEN_TAG) || self.at(i, OPEN_EXPR) {
                self.push(segment..i, Highlight::String);
                i = if self.at(i, OPEN_COMMENT) {
                    self.comment(i)
                } else {
                    self.code(i, self.at(i, OPEN_TAG))
                };
                segment = i;
                continue;
            }
            i += self.char_len(i);
        }

        self.push(segment..i, Highlight::String);
        i
    }

    // --- Volt code ------------------------------------------------------------

    fn comment(&mut self, start: usize) -> usize {
        let end = self.find(start + 2, CLOSE_COMMENT);
        if end.is_none() {
            self.out.unterminated.push(start..start + 2);
        }
        let end = end.map_or(self.bytes.len(), |at| at + 2);
        self.push(start..end, Highlight::Comment);
        self.out.comments.push(start..end);
        end
    }

    /// A `{% … %}` tag or `{{ … }}` print. `is_tag` selects the closer and
    /// whether the first word is a tag name.
    fn code(&mut self, start: usize, is_tag: bool) -> usize {
        let close = if is_tag { CLOSE_TAG } else { CLOSE_EXPR };
        let mut i = start + 2;
        if self.at(i, "-") || self.at(i, "~") {
            i += 1;
        }
        self.push(start..i, Highlight::Punctuation);
        let opener_end = i;

        let mut tag_name: Option<String> = None;
        let mut name_range: Option<Range<usize>> = None;
        let mut argument: Option<Range<usize>> = None;
        let mut last: Option<(Range<usize>, Highlight)> = None;
        let mut groups: Vec<u8> = Vec::new();
        let mut closed = false;
        let mut first_word = true;

        while i < self.bytes.len() {
            let b = self.bytes[i];

            // Closing delimiter, unless we are inside `(…)`, `[…]` or `{…}`.
            if groups.is_empty()
                && (self.at(i, close) || ((b == b'-' || b == b'~') && self.at(i + 1, close)))
            {
                let trimmed = !self.at(i, close);
                let end = i + usize::from(trimmed) + close.len();
                self.push(i..end, Highlight::Punctuation);
                self.out.code_ranges.push(start..end);
                i = end;
                closed = true;
                break;
            }

            if b.is_ascii_whitespace() {
                i += 1;
                continue;
            }

            let token_start = i;
            if b == b'"' || b == b'\'' {
                let (end, closed_string) = self.string_end(i);
                self.push(i..end, Highlight::String);
                if !closed_string {
                    self.out.unterminated_strings.push(i..end);
                }
                i = end;
            } else if b.is_ascii_digit() {
                i = self.number_end(i);
                self.push(token_start..i, Highlight::Number);
            } else if is_ident_start(b) || b >= 0x80 {
                i = self.ident_end(i);
                let word = &self.text[token_start..i];
                let next = self.text[i..].trim_start().bytes().next();
                let is_tag_name = is_tag && first_word;
                let declaration = is_tag
                    && !is_tag_name
                    && argument.is_none()
                    && tag_name
                        .as_deref()
                        .is_some_and(|n| matches!(n, "block" | "macro"));
                let last_text = last.as_ref().map(|(r, _)| &self.text[r.clone()]);
                let kind = if is_tag_name {
                    let name = word.to_ascii_lowercase();
                    name_range = Some(token_start..i);
                    tag_name = Some(name);
                    Highlight::Keyword
                } else if declaration {
                    argument = Some(token_start..i);
                    if tag_name.as_deref() == Some("macro") {
                        Highlight::Function
                    } else {
                        Highlight::Property
                    }
                } else if last_text == Some("|") {
                    Highlight::Function
                } else if last_text == Some(".") {
                    if next == Some(b'(') {
                        Highlight::FunctionCall
                    } else {
                        Highlight::Property
                    }
                } else if CONSTANTS.contains(&word) {
                    Highlight::Constant
                } else if EXPR_KEYWORDS.contains(&word) {
                    Highlight::Keyword
                } else if next == Some(b'(') {
                    Highlight::FunctionCall
                } else {
                    Highlight::Variable
                };
                self.push(token_start..i, kind);
                first_word = false;
            } else {
                match b {
                    b'(' | b'[' | b'{' => {
                        if groups.len() < 128 {
                            groups.push(b);
                        }
                    }
                    b')' | b']' | b'}' => {
                        let wanted = match b {
                            b')' => b'(',
                            b']' => b'[',
                            _ => b'{',
                        };
                        if groups.last() == Some(&wanted) {
                            groups.pop();
                        } else if !groups.is_empty() {
                            // Recover so the closing `%}`/`}}` is still found;
                            // the bracket check reports the mismatch.
                            groups.clear();
                        }
                    }
                    _ => {}
                }

                let len = self.operator_len(i);
                i += len;
                let kind = if matches!(
                    b,
                    b'(' | b')' | b'[' | b']' | b'{' | b'}' | b',' | b'.' | b'|'
                ) {
                    Highlight::Punctuation
                } else {
                    Highlight::Operator
                };
                self.push(token_start..i, kind);
            }

            last = self.out.tokens.last().map(|t| (t.range.clone(), t.kind));
        }

        if !closed {
            self.out.unterminated.push(start..opener_end);
            // Still let the bracket check inspect the rest so an unbalanced
            // bracket is reported instead of only the missing closer.
            self.out.code_ranges.push(start..self.bytes.len());
        }

        if closed {
            if let Some(name) = tag_name {
                let tag = Tag {
                    name: name.clone(),
                    name_range: name_range.unwrap_or(start..start + 2),
                    argument,
                    range: start..i,
                    paired: match name.as_str() {
                        "block" => true,
                        // `set` is inline in Volt: {% set name = value %}.
                        "set" => false,
                        other => is_paired_tag(other),
                    },
                };
                let is_raw = name == "verbatim" || name == "raw";
                self.out.tags.push(tag);

                if is_raw {
                    return self
                        .find_tag(i, &format!("end{name}"))
                        .unwrap_or(self.bytes.len());
                }
            }
        }

        i
    }

    fn string_end(&self, start: usize) -> (usize, bool) {
        let quote = self.bytes[start];
        let mut i = start + 1;
        while i < self.bytes.len() {
            match self.bytes[i] {
                b'\\' => i = (i + 2).min(self.bytes.len()),
                b'\n' => return (i, false),
                c if c == quote => return (i + 1, true),
                _ => i += self.char_len(i),
            }
        }
        (i, false)
    }

    fn number_end(&self, from: usize) -> usize {
        let mut i = from;
        if self.bytes[i..].starts_with(b"0x") || self.bytes[i..].starts_with(b"0X") {
            i += 2;
            while i < self.bytes.len()
                && (self.bytes[i].is_ascii_hexdigit() || self.bytes[i] == b'_')
            {
                i += 1;
            }
            return i;
        }

        while i < self.bytes.len() && (self.bytes[i].is_ascii_digit() || self.bytes[i] == b'_') {
            i += 1;
        }
        if i + 1 < self.bytes.len() && self.bytes[i] == b'.' && self.bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < self.bytes.len() && (self.bytes[i].is_ascii_digit() || self.bytes[i] == b'_')
            {
                i += 1;
            }
        }
        if matches!(self.bytes.get(i), Some(b'e' | b'E')) {
            let mut j = i + 1;
            if matches!(self.bytes.get(j), Some(b'+' | b'-')) {
                j += 1;
            }
            if self.bytes.get(j).is_some_and(u8::is_ascii_digit) {
                i = j;
                while i < self.bytes.len() && self.bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
        i
    }

    fn ident_end(&self, mut i: usize) -> usize {
        while i < self.bytes.len() {
            let b = self.bytes[i];
            if b.is_ascii_alphanumeric() || b == b'_' {
                i += 1;
            } else if b >= 0x80 {
                i += self.char_len(i);
            } else {
                break;
            }
        }
        i
    }

    fn operator_len(&self, i: usize) -> usize {
        const THREE: &[&str] = &["===", "!=="];
        const TWO: &[&str] = &[
            "==", "!=", ">=", "<=", "&&", "||", "??", "=>", "..", "->", "::",
        ];
        if THREE.iter().any(|op| self.at(i, op)) {
            3
        } else if TWO.iter().any(|op| self.at(i, op)) {
            2
        } else {
            1
        }
    }

    /// Start of the next `{% name … %}` tag after `from`.
    fn find_tag(&self, from: usize, name: &str) -> Option<usize> {
        let mut at = from;
        while let Some(open) = self.find(at, OPEN_TAG) {
            let mut i = open + 2;
            if matches!(self.bytes.get(i), Some(b'-' | b'~')) {
                i += 1;
            }
            while self.bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
                i += 1;
            }
            if self.text[i..].starts_with(name) {
                let after = i + name.len();
                if self
                    .bytes
                    .get(after)
                    .is_none_or(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
                {
                    return Some(open);
                }
            }
            at = open + 2;
        }
        None
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(String, Highlight)> {
        lex(text)
            .tokens
            .into_iter()
            .map(|t| (text[t.range].to_owned(), t.kind))
            .collect()
    }

    #[test]
    fn lexes_tags_prints_comments_and_html() {
        let text = r#"<div class="card">{{ user.name|upper }}</div>{# note #}"#;
        let lexed = lex(text);
        assert_eq!(lexed.tags.len(), 0);
        assert_eq!(lexed.comments.len(), 1);
        let found = kinds(text);
        assert!(found
            .iter()
            .any(|(s, k)| s == "user" && *k == Highlight::Variable));
        assert!(found
            .iter()
            .any(|(s, k)| s == "name" && *k == Highlight::Property));
        assert!(found
            .iter()
            .any(|(s, k)| s == "upper" && *k == Highlight::Function));
        assert!(found
            .iter()
            .any(|(s, k)| s == "<div" && *k == Highlight::Tag));
        assert!(found
            .iter()
            .any(|(s, k)| s == "\"card\"" && *k == Highlight::String));
    }

    #[test]
    fn collects_tags_arguments_and_pairs() {
        let text = "{% extends \"layout.volt\" %}{% block content %}{% if user %}{{ user.name }}{% endif %}{% endblock %}";
        let lexed = lex(text);
        let names: Vec<_> = lexed.tags.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["extends", "block", "if", "endif", "endblock"]);
        assert_eq!(
            lexed.tags[1].argument.as_ref().map(|r| &text[r.clone()]),
            Some("content")
        );
        assert!(lexed.tags[2].paired);
        assert!(!lexed.tags[0].paired);
    }

    #[test]
    fn verbatim_body_is_not_lexed_as_volt() {
        let text = "{% verbatim %}{{ not_a_variable }}{% if x %}{% endverbatim %}<p>{{ name }}</p>";
        let lexed = lex(text);
        let names: Vec<_> = lexed.tags.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["verbatim", "endverbatim"]);
        let tokens = kinds(text);
        assert!(!tokens.iter().any(|(s, _)| s == "not_a_variable"));
        assert!(tokens.iter().any(|(s, _)| s == "name"));
    }

    #[test]
    fn reports_unterminated_delimiters_and_strings() {
        assert_eq!(lex("<p>{{ name </p>").unterminated.len(), 1);
        assert_eq!(lex("{# note").unterminated.len(), 1);
        assert_eq!(lex("{% if x").unterminated.len(), 1);

        let lexed = lex("{% if \"abc %}x{% endif %}");
        assert_eq!(lexed.unterminated_strings.len(), 1);
    }

    #[test]
    fn sample_tokens_are_sorted_non_overlapping_and_on_char_boundaries() {
        let text = include_str!("../samples/index.volt");
        let lexed = lex(text);
        assert!(lexed
            .tokens
            .windows(2)
            .all(|w| w[0].range.end <= w[1].range.start));
        assert!(lexed.tokens.iter().all(|t| t.range.start < t.range.end
            && text.is_char_boundary(t.range.start)
            && text.is_char_boundary(t.range.end)));
        assert!(lexed.tokens.iter().all(|t| t.range.end <= text.len()));
    }

    #[test]
    fn tokens_are_sorted_non_overlapping_and_on_char_boundaries() {
        let text = "😀{% if 用户名 == \"值\" %}é{% endif %}";
        let lexed = lex(text);
        assert!(lexed
            .tokens
            .windows(2)
            .all(|w| w[0].range.end <= w[1].range.start));
        assert!(lexed
            .tokens
            .iter()
            .all(|t| text.is_char_boundary(t.range.start) && text.is_char_boundary(t.range.end)));
    }
}

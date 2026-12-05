//! Position-aware completion for Volt: tags after `{%`, filters after `|`,
//! tests after `is`, and functions/constants/variables inside expressions.

use openidea_plugin::providers::{CompletionItem, CompletionKind, Document};
use openidea_plugin::text::{offset, position};
use openidea_plugin::{Position, Range as EditorRange};

use crate::docs;
use crate::lexer;

pub const TAGS: &[&str] = &[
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
    "endswitch",
    "endverbatim",
    "extends",
    "for",
    "if",
    "include",
    "macro",
    "return",
    "set",
    "switch",
    "verbatim",
];

pub const FILTERS: &[&str] = &[
    "abs",
    "capitalize",
    "convert_encoding",
    "default",
    "e",
    "escape",
    "escape_attr",
    "escape_css",
    "escape_js",
    "format",
    "join",
    "json_decode",
    "json_encode",
    "keys",
    "left_trim",
    "length",
    "lower",
    "nl2br",
    "right_trim",
    "slashes",
    "slice",
    "sort",
    "stripslashes",
    "striptags",
    "trim",
    "upper",
    "url_encode",
];

pub const FUNCTIONS: &[&str] = &[
    "constant",
    "content",
    "date",
    "dump",
    "get_content",
    "partial",
    "static_url",
    "super",
    "time",
    "url",
    "version",
    "version_id",
];

pub const TESTS: &[&str] = &["defined", "empty", "even", "iterable", "null", "odd"];
pub const CONSTANTS: &[&str] = &["true", "false", "null"];
pub const EXPRESSION_KEYWORDS: &[&str] = &["and", "in", "is", "not", "or"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Tag,
    Filter,
    Test,
    Expression,
    Html,
    None,
}

pub fn slot_at(text: &str, offset: usize) -> Slot {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = &text[..offset];

    let opener = [
        (before.rfind(lexer::OPEN_TAG), lexer::OPEN_TAG),
        (before.rfind(lexer::OPEN_EXPR), lexer::OPEN_EXPR),
        (before.rfind(lexer::OPEN_COMMENT), lexer::OPEN_COMMENT),
    ]
    .into_iter()
    .filter_map(|(at, opener)| at.map(|at| (at, opener)))
    .max_by_key(|(at, _)| *at);

    let closer = [lexer::CLOSE_TAG, lexer::CLOSE_EXPR, lexer::CLOSE_COMMENT]
        .iter()
        .filter_map(|closer| before.rfind(closer))
        .max();

    let Some((open_at, opener)) = opener.filter(|(at, _)| closer.is_none_or(|c| c < *at)) else {
        return Slot::Html;
    };
    if opener == lexer::OPEN_COMMENT {
        return Slot::None;
    }

    let mut inside = &before[open_at + 2..];
    inside = inside.trim_start_matches(['-', '~']).trim_start();

    // Do not suggest names inside an unterminated string literal.
    if has_odd_quotes(inside) {
        return Slot::None;
    }

    let inside = inside.trim_end();
    if inside.ends_with('.') {
        // Member access: the PHP side decides what can follow the dot.
        return Slot::None;
    }
    if opener == lexer::OPEN_TAG {
        if inside.is_empty() {
            return Slot::Tag;
        }
        if !inside.contains(char::is_whitespace) {
            // Still typing the tag name itself.
            return Slot::Tag;
        }
    }

    if let Some(pipe) = inside.rfind('|') {
        let suffix = &inside[pipe + 1..];
        let single_pipe = !inside[..pipe].ends_with('|');
        if single_pipe
            && suffix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Slot::Filter;
        }
    }

    if is_test_position(inside) {
        return Slot::Test;
    }

    Slot::Expression
}

/// `is`, `is not` and `is not def…` all complete tests.
fn is_test_position(inside: &str) -> bool {
    let words: Vec<&str> = inside.split_whitespace().collect();
    let Some(at) = words.iter().rposition(|w| *w == "is") else {
        return false;
    };
    let rest = &words[at + 1..];
    !rest.iter().any(|w| matches!(*w, "and" | "or"))
        && rest.iter().all(|w| *w == "not" || is_identifier(w))
}

fn has_odd_quotes(text: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in text.chars() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
        }
    }
    quote.is_some()
}

/// Variables introduced by `set`, `for` and `macro` anywhere in the document.
pub fn variables(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let lexed = lexer::lex(text);

    for tag in &lexed.tags {
        let end = tag.range.end.saturating_sub(2).min(text.len());
        let start = tag.name_range.end.min(end);
        let body = text[start..end]
            .trim()
            .trim_end_matches(['-', '~'])
            .trim_end();

        match tag.name.as_str() {
            "set" => {
                if let Some(name) = body
                    .split(|c: char| c.is_whitespace() || c == '=')
                    .find(|s| is_identifier(s))
                {
                    names.push(name.to_owned());
                }
            }
            "for" => {
                let words: Vec<&str> = body.split_whitespace().collect();
                let before_in = words
                    .iter()
                    .position(|w| *w == "in")
                    .map_or(words.as_slice(), |at| &words[..at]);
                for name in before_in {
                    for name in name.split(',') {
                        if is_identifier(name) {
                            names.push(name.to_owned());
                        }
                    }
                }
                names.push("loop".to_owned());
            }
            "macro" => {
                if let Some(open) = body.find('(') {
                    if let Some(close) = body[open..].find(')').map(|at| open + at) {
                        for part in body[open + 1..close].split(',') {
                            if let Some(name) = part
                                .split('=')
                                .next()
                                .map(str::trim)
                                .filter(|s| is_identifier(s))
                            {
                                names.push(name.to_owned());
                            }
                        }
                    }
                }
            }
            "with" => {
                // {% with {'name': value} %} exposes the hash keys as variables.
                for part in body.split(',') {
                    if let Some((key, _)) = part.split_once(':') {
                        let key = key.trim().trim_matches(['{', '}', '\'', '"', ' ']);
                        if is_identifier(key) {
                            names.push(key.to_owned());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    names.retain(|name| !name.is_empty() && !lexer::EXPR_KEYWORDS.contains(&name.as_str()));
    names.sort();
    names.dedup();
    names
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn completion(doc: &Document, at: Position) -> Vec<CompletionItem> {
    if doc.language != "volt" {
        return Vec::new();
    }
    let Some(offset) = offset(&doc.text, at) else {
        return Vec::new();
    };
    let slot = slot_at(&doc.text, offset);
    if matches!(slot, Slot::Html | Slot::None) {
        return Vec::new();
    }

    let (word_start, word_end) = word_range(&doc.text, offset);
    if doc
        .text
        .as_bytes()
        .get(word_start)
        .is_some_and(u8::is_ascii_digit)
    {
        return Vec::new();
    }
    let replace = EditorRange::new(
        position(&doc.text, word_start),
        position(&doc.text, word_end),
    );

    match slot {
        Slot::Tag => TAGS
            .iter()
            .map(|name| {
                let mut item = CompletionItem::new(name, CompletionKind::Keyword);
                item.detail = Some("Volt 标签".into());
                item.documentation =
                    docs::tag(name).map(|summary| docs::markdown("标签", name, summary));
                item.replace = Some(replace);
                item
            })
            .collect(),
        Slot::Filter => FILTERS
            .iter()
            .map(|name| {
                let mut item = CompletionItem::new(name, CompletionKind::Function);
                item.detail = Some("Volt 过滤器".into());
                item.documentation =
                    docs::filter(name).map(|summary| docs::markdown("过滤器", name, summary));
                item.replace = Some(replace);
                item
            })
            .collect(),
        Slot::Test => TESTS
            .iter()
            .map(|name| {
                let mut item = CompletionItem::new(name, CompletionKind::Keyword);
                item.detail = Some("Volt 测试".into());
                item.replace = Some(replace);
                item
            })
            .collect(),
        Slot::Expression => {
            let mut items = Vec::new();
            let mut seen = Vec::new();

            for name in FUNCTIONS {
                seen.push((*name).to_owned());
                let mut item = CompletionItem::new(name, CompletionKind::Function);
                item.detail = Some("Volt 函数".into());
                item.documentation =
                    docs::function(name).map(|summary| docs::markdown("函数", name, summary));
                item.replace = Some(replace);
                items.push(item);
            }
            for name in CONSTANTS {
                seen.push((*name).to_owned());
                let mut item = CompletionItem::new(name, CompletionKind::Constant);
                item.detail = Some("Volt 常量".into());
                item.replace = Some(replace);
                items.push(item);
            }
            for name in EXPRESSION_KEYWORDS {
                seen.push((*name).to_owned());
                let mut item = CompletionItem::new(name, CompletionKind::Keyword);
                item.detail = Some("Volt 关键字".into());
                item.replace = Some(replace);
                items.push(item);
            }
            let variables = variables(&doc.text);
            for name in variables {
                if seen.iter().any(|s| s == &name) {
                    continue;
                }
                let mut item = CompletionItem::new(&name, CompletionKind::Variable);
                item.detail = Some("模板变量".into());
                item.replace = Some(replace);
                items.push(item);
            }
            items
        }
        Slot::Html | Slot::None => Vec::new(),
    }
}

fn word_range(text: &str, offset: usize) -> (usize, usize) {
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut start = offset;
    while start > 0 && is_word(text.as_bytes()[start - 1]) {
        start -= 1;
    }
    let mut end = offset;
    while end < text.len() && is_word(text.as_bytes()[end]) {
        end += 1;
    }
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(marked: &str) -> Vec<String> {
        let offset = marked.find('^').unwrap();
        let text = marked.replacen('^', "", 1);
        let doc = Document {
            path: "/project/views/index.volt".into(),
            language: "volt".into(),
            version: 1,
            text,
        };
        completion(&doc, position(&doc.text, offset))
            .into_iter()
            .map(|i| i.label)
            .collect()
    }

    #[test]
    fn completes_tag_names_after_open_tag() {
        let found = labels("{% i^");
        assert!(found.contains(&"if".to_owned()));
        assert!(found.contains(&"include".to_owned()));
        assert!(!found.contains(&"upper".to_owned()));
    }

    #[test]
    fn completes_filters_after_pipe() {
        let found = labels("{{ user.name|u^");
        assert!(found.contains(&"upper".to_owned()));
        assert!(!found.contains(&"if".to_owned()));
    }

    #[test]
    fn completes_functions_constants_and_variables_in_expressions() {
        let found = labels("{% set user = fetch() %}{{ us^ }}");
        assert!(found.contains(&"user".to_owned()));
        assert!(found.contains(&"partial".to_owned()));
        assert!(found.contains(&"true".to_owned()));
    }

    #[test]
    fn extracts_loop_and_macro_variables() {
        let names = variables("{% for key, item in items %}{{ item }}{% endfor %}{% macro card(title, body) %}{% endmacro %}{% set total = 1 %}");
        assert!(names.contains(&"key".to_owned()));
        assert!(names.contains(&"item".to_owned()));
        assert!(names.contains(&"title".to_owned()));
        assert!(names.contains(&"body".to_owned()));
        assert!(names.contains(&"total".to_owned()));
    }

    #[test]
    fn completes_tests_after_is_and_is_not() {
        assert!(labels("{% if user is e^ %}").contains(&"empty".to_owned()));
        assert!(labels("{% if user is not e^ %}").contains(&"even".to_owned()));
        assert!(!labels("{% if user is empty and^ %}").contains(&"empty".to_owned()));
    }

    #[test]
    fn stays_quiet_in_html_comments_and_strings() {
        assert!(labels("<p>na^</p>").is_empty());
        assert!(labels("{# na^ #}").is_empty());
        assert!(labels("{{ 'na^' }}").is_empty());
    }
}

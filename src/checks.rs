//! Structural Volt checks: paired tags, delimiters, strings, brackets and the
//! arguments of well-known tags. They back both the diagnostics provider and
//! the quick fixes.

use std::ops::Range;

use openidea_plugin::text::position;
use openidea_plugin::{Diagnostic, Severity};

use crate::lexer::{self, Lexed, Tag, CLOSE_TAG, OPEN_COMMENT, OPEN_EXPR, OPEN_TAG};

pub const UNCLOSED_TAG: &str = "volt-unclosed-tag";
pub const UNEXPECTED_END_TAG: &str = "volt-unexpected-end-tag";
pub const UNTERMINATED_DELIMITER: &str = "volt-unterminated-delimiter";
pub const UNTERMINATED_STRING: &str = "volt-unterminated-string";
pub const UNBALANCED_BRACKET: &str = "volt-unbalanced-bracket";
pub const UNEXPECTED_TAG: &str = "volt-unexpected-tag";
pub const UNKNOWN_TAG: &str = "volt-unknown-tag";
pub const MISSING_ARGUMENT: &str = "volt-missing-argument";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub title: String,
    pub at: usize,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub code: &'static str,
    pub range: Range<usize>,
    pub message: String,
    pub severity: Severity,
    pub fix: Option<Fix>,
}

impl Finding {
    fn error(code: &'static str, range: Range<usize>, message: impl Into<String>) -> Self {
        Self {
            code,
            range,
            message: message.into(),
            severity: Severity::Error,
            fix: None,
        }
    }

    fn warning(code: &'static str, range: Range<usize>, message: impl Into<String>) -> Self {
        Self {
            code,
            range,
            message: message.into(),
            severity: Severity::Warning,
            fix: None,
        }
    }

    fn hint(code: &'static str, range: Range<usize>, message: impl Into<String>) -> Self {
        Self {
            code,
            range,
            message: message.into(),
            severity: Severity::Hint,
            fix: None,
        }
    }
}

pub fn check(text: &str) -> Vec<Finding> {
    let lexed = lexer::lex(text);
    check_lexed(text, &lexed)
}

pub fn check_lexed(text: &str, lexed: &Lexed) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut open: Vec<&Tag> = Vec::new();

    for tag in &lexed.tags {
        let name = tag.name.as_str();

        if let Some(base) = lexer::paired_base(name) {
            match open.iter().rposition(|t| t.name == base) {
                Some(at) => {
                    for inner in open.split_off(at + 1) {
                        out.push(unclosed_tag(text, inner, Some(tag.range.start)));
                    }
                    open.pop();
                }
                None => {
                    out.push(Finding::error(
                        UNEXPECTED_END_TAG,
                        tag.range.clone(),
                        format!("结束标签 {{% {name} %}} 没有对应的开始标签。"),
                    ));
                }
            }
            if !body(text, tag).is_empty() {
                out.push(Finding::error(
                    UNEXPECTED_TAG,
                    tag.range.clone(),
                    format!("结束标签 {{% {name} %}} 不接受参数。"),
                ));
            }
            continue;
        }

        if name.starts_with("end") {
            out.push(Finding::hint(
                UNKNOWN_TAG,
                tag.name_range.clone(),
                format!("未知的结束标签 “{name}”；如果是 Volt 扩展提供的标签可以忽略。"),
            ));
            continue;
        }

        match name {
            "elseif" => {
                if open.last().map(|t| t.name.as_str()) != Some("if") {
                    out.push(Finding::error(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% elseif %} 只能直接出现在 {% if %} 块中。",
                    ));
                }
            }
            "else" => {
                if !matches!(open.last().map(|t| t.name.as_str()), Some("if" | "for")) {
                    out.push(Finding::error(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% else %} 只能出现在 {% if %} 或 {% for %} 块中。",
                    ));
                }
            }
            "elsefor" => {
                if open.last().map(|t| t.name.as_str()) != Some("for") {
                    out.push(Finding::error(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% elsefor %} 只能出现在 {% for %} 块中。",
                    ));
                }
            }
            "case" => {
                if open.last().map(|t| t.name.as_str()) != Some("switch") {
                    out.push(Finding::error(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% case %} 只能出现在 {% switch %} 块中。",
                    ));
                }
            }
            "break" => {
                if !open
                    .iter()
                    .any(|t| matches!(t.name.as_str(), "for" | "switch"))
                {
                    out.push(Finding::warning(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% break %} 位于循环或 switch 之外。",
                    ));
                }
            }
            "continue" => {
                if !open.iter().any(|t| t.name.as_str() == "for") {
                    out.push(Finding::warning(
                        UNEXPECTED_TAG,
                        tag.range.clone(),
                        "{% continue %} 位于循环之外。",
                    ));
                }
            }
            _ => {}
        }

        if !lexer::KNOWN_TAGS.contains(&name) {
            out.push(Finding::hint(
                UNKNOWN_TAG,
                tag.name_range.clone(),
                format!("未知标签 “{name}”；Volt 扩展可以注册自定义标签，因此这里只作提示。"),
            ));
        }

        check_arguments(text, tag, &mut out);

        if tag.paired {
            open.push(tag);
        }
    }

    for tag in open {
        out.push(unclosed_tag(text, tag, None));
    }

    for range in &lexed.unterminated {
        let opener = text.get(range.clone()).unwrap_or(OPEN_TAG);
        let closer = match opener {
            OPEN_COMMENT => lexer::CLOSE_COMMENT,
            OPEN_EXPR => lexer::CLOSE_EXPR,
            _ => CLOSE_TAG,
        };
        out.push(Finding::error(
            UNTERMINATED_DELIMITER,
            range.clone(),
            format!("“{opener}”没有对应的“{closer}”。"),
        ));
    }

    for range in &lexed.unterminated_strings {
        out.push(Finding::error(
            UNTERMINATED_STRING,
            range.clone(),
            "字符串缺少结束引号。",
        ));
    }

    out.extend(brackets(text, lexed));

    out.sort_by_key(|f| (f.range.start, f.range.end, f.code));
    out.dedup_by(|a, b| a.code == b.code && a.range == b.range);
    out
}

fn unclosed_tag(text: &str, tag: &Tag, parent_end: Option<usize>) -> Finding {
    let name = tag.name.as_str();
    let closer = format!("{{% end{name} %}}");
    Finding {
        code: UNCLOSED_TAG,
        range: tag.name_range.clone(),
        message: format!("标签 “{name}” 没有闭合：缺少 {{% end{name} %}}。"),
        severity: Severity::Error,
        fix: Some(closing_fix(text, tag.range.start, &closer, parent_end)),
    }
}

/// Insert the opening tag's end tag with its indentation, either before the
/// enclosing end tag or at the end of the file.
fn closing_fix(text: &str, opener: usize, closer: &str, parent_end: Option<usize>) -> Fix {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let line_start = |at: usize| text[..at.min(text.len())].rfind('\n').map_or(0, |i| i + 1);
    let indent_of = |at: usize| {
        let line = &text[line_start(at)..];
        &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
    };
    let indent = indent_of(opener);
    let title = format!("插入 {closer}");

    let Some(at) = parent_end else {
        let insert = if text.ends_with('\n') {
            format!("{indent}{closer}{newline}")
        } else {
            format!("{newline}{indent}{closer}")
        };
        return Fix {
            title,
            at: text.len(),
            text: insert,
        };
    };

    if line_start(opener) == line_start(at) {
        return Fix {
            title,
            at,
            text: closer.to_owned(),
        };
    }

    if text[line_start(at)..at].trim().is_empty() {
        return Fix {
            title,
            at: line_start(at),
            text: format!("{indent}{closer}{newline}"),
        };
    }

    Fix {
        title,
        at,
        text: format!("{newline}{indent}{closer}{newline}{}", indent_of(at)),
    }
}

fn body<'a>(text: &'a str, tag: &Tag) -> &'a str {
    let end = tag.range.end.saturating_sub(2).min(text.len());
    let start = tag.name_range.end.min(end);
    text[start..end]
        .trim()
        .trim_end_matches(['-', '~'])
        .trim_end()
}

fn check_arguments(text: &str, tag: &Tag, out: &mut Vec<Finding>) {
    let name = tag.name.as_str();
    let body = body(text, tag);

    match name {
        "if" | "elseif" => {
            if body.is_empty() {
                out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    format!("{{% {name} %}} 后面缺少条件表达式。"),
                ));
            }
        }
        "for" => {
            let words: Vec<&str> = body.split_whitespace().collect();
            match words.iter().position(|w| *w == "in") {
                None => out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    "Volt 循环应写成 {% for item in items %}。",
                )),
                Some(at) if words[at + 1..].is_empty() => out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    "{% for %} 的 “in” 后面缺少要遍历的表达式。",
                )),
                Some(_) => {}
            }
        }
        "switch" => {
            if body.is_empty() {
                out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    "{% switch %} 后面缺少要判断的表达式。",
                ));
            }
        }
        "include" | "extends" => {
            if body.is_empty() {
                out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    format!("{{% {name} %}} 后面缺少模板名。"),
                ));
            }
        }
        "block" | "macro" => {
            if tag.argument.is_none() {
                out.push(Finding::error(
                    MISSING_ARGUMENT,
                    tag.name_range.clone(),
                    format!("{{% {name} %}} 后面缺少名称。"),
                ));
            }
        }
        _ => {}
    }
}

fn brackets(text: &str, lexed: &Lexed) -> Vec<Finding> {
    let mut out = Vec::new();

    for range in &lexed.code_ranges {
        let start = range.start + 2;
        let end = range.end.saturating_sub(2).max(start);
        if start >= end {
            continue;
        }
        let bytes = text.as_bytes();
        let mut stack: Vec<(u8, usize)> = Vec::new();
        let mut i = start;

        while i < end {
            match bytes[i] {
                b'\'' | b'"' => {
                    let quote = bytes[i];
                    i += 1;
                    while i < end && bytes[i] != quote {
                        if bytes[i] == b'\\' {
                            i += 1;
                            if i < end {
                                i += text[i..].chars().next().map_or(1, char::len_utf8);
                            }
                        } else if bytes[i] == b'\n' {
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    i += 1;
                }
                b'(' | b'[' | b'{' => {
                    stack.push((bytes[i], i));
                    i += 1;
                }
                b')' | b']' | b'}' => {
                    let wanted = match bytes[i] {
                        b')' => b'(',
                        b']' => b'[',
                        _ => b'{',
                    };
                    match stack.last() {
                        Some((open, _)) if *open == wanted => {
                            stack.pop();
                        }
                        Some((open, at)) => {
                            out.push(Finding::error(
                                UNBALANCED_BRACKET,
                                *at..*at + 1,
                                format!("“{}”被“{}”错误地关闭。", *open as char, bytes[i] as char),
                            ));
                            stack.clear();
                            break;
                        }
                        None => {
                            out.push(Finding::error(
                                UNBALANCED_BRACKET,
                                i..i + 1,
                                format!("多余的“{}”。", bytes[i] as char),
                            ));
                            break;
                        }
                    }
                    i += 1;
                }
                _ => i += 1,
            }
        }

        if let Some((open, at)) = stack.last() {
            out.push(Finding::error(
                UNBALANCED_BRACKET,
                *at..*at + 1,
                format!("“{}”没有闭合。", *open as char),
            ));
        }
    }

    out
}

/// Convert findings to diagnostics with UTF-16 ranges.
pub fn diagnostics(text: &str, findings: &[Finding]) -> Vec<Diagnostic> {
    findings
        .iter()
        .take(512)
        .map(|f| {
            Diagnostic::new(
                openidea_plugin::Range::new(
                    position(text, f.range.start),
                    position(text, f.range.end),
                ),
                f.severity,
                f.message.clone(),
            )
            .code(f.code)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(text: &str) -> Vec<(&'static str, String)> {
        check(text)
            .into_iter()
            .map(|f| (f.code, text[f.range].to_owned()))
            .collect()
    }

    #[test]
    fn balanced_volt_is_clean() {
        let text = "{% extends \"layout.volt\" %}\n{% block content %}\n{% for item in items %}\n{% if item.active %}{{ item.name|upper }}{% else %}-{% endif %}\n{% endfor %}\n{% endblock %}";
        assert!(codes(text).is_empty(), "{:?}", codes(text));
    }

    #[test]
    fn reports_unclosed_and_unexpected_end_tags() {
        assert_eq!(
            codes("{% for a in b %}{% if a %}{% endfor %}")[0].0,
            UNCLOSED_TAG
        );
        assert_eq!(codes("{% endif %}")[0].0, UNEXPECTED_END_TAG);
        assert_eq!(codes("{% if %}")[0].0, MISSING_ARGUMENT);
        assert_eq!(codes("{% else %}")[0].0, UNEXPECTED_TAG);
    }

    #[test]
    fn reports_unterminated_delimiters_strings_and_brackets() {
        assert!(codes("<p>{{ name </p>")
            .iter()
            .any(|(c, _)| *c == UNTERMINATED_DELIMITER));
        assert!(codes("{% if \"abc %}x{% endif %}")
            .iter()
            .any(|(c, _)| *c == UNTERMINATED_STRING));
        assert!(codes("{{ f(a] }}")
            .iter()
            .any(|(c, _)| *c == UNBALANCED_BRACKET));
        assert!(codes("{% if (a %}x{% endif %}")
            .iter()
            .any(|(c, _)| *c == UNBALANCED_BRACKET));
    }

    #[test]
    fn unknown_tags_are_hints_not_errors() {
        let found = check("{% custom %}");
        assert!(found
            .iter()
            .any(|f| f.code == UNKNOWN_TAG && f.severity == Severity::Hint));
    }

    #[test]
    fn fix_inserts_end_tag_at_end_of_file() {
        let text = "{% if a %}\n<p>x</p>\n";
        let fix = check(text).into_iter().find_map(|f| f.fix).unwrap();
        assert_eq!(fix.title, "插入 {% endif %}");
        assert_eq!(fix.text, "{% endif %}\n");
        let fixed = format!("{}{}{}", &text[..fix.at], fix.text, &text[fix.at..]);
        assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
    }

    #[test]
    fn fix_closes_before_parent_end_tag() {
        let text = "{% block a %}\n    {% if a %}\n        x\n{% endblock %}\n";
        let fix = check(text).into_iter().find_map(|f| f.fix).unwrap();
        assert_eq!(fix.title, "插入 {% endif %}");
        let fixed = format!("{}{}{}", &text[..fix.at], fix.text, &text[fix.at..]);
        assert!(check(&fixed).is_empty(), "{:?}\n{fixed}", check(&fixed));
    }
}

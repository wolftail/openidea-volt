//! Hover documentation for Volt tags, filters and functions.

use openidea_plugin::hover::{Hover, HoverProvider};
use openidea_plugin::providers::Document;
use openidea_plugin::text::{offset, position};
use openidea_plugin::{Position, Range as EditorRange};

use crate::docs;
use openidea_plugin::syntax::Highlight;

use crate::lexer;

pub fn hover(doc: &Document, at: Position) -> Option<Hover> {
    if doc.language != "volt" || doc.text.len() > 256 << 10 {
        return None;
    }
    let at = offset(&doc.text, at)?;
    let lexed = lexer::lex(&doc.text);

    if let Some(tag) = lexed
        .tags
        .iter()
        .find(|tag| tag.range.start <= at && at <= tag.range.end)
    {
        if tag.name_range.start <= at && at <= tag.name_range.end {
            let summary = docs::tag(&tag.name)?;
            let span = EditorRange::new(
                position(&doc.text, tag.name_range.start),
                position(&doc.text, tag.name_range.end),
            );
            return Some(Hover::new(docs::markdown("标签", &tag.name, summary)).range(span));
        }
    }

    let index = lexed
        .tokens
        .iter()
        .position(|token| token.range.start <= at && at < token.range.end)?;
    let token = &lexed.tokens[index];
    let word = &doc.text[token.range.clone()];
    let span = EditorRange::new(
        position(&doc.text, token.range.start),
        position(&doc.text, token.range.end),
    );

    let previous = index.checked_sub(1).and_then(|i| lexed.tokens.get(i));
    if previous.is_some_and(|p| &doc.text[p.range.clone()] == "|") {
        if let Some(summary) = docs::filter(word) {
            return Some(Hover::new(docs::markdown("过滤器", word, summary)).range(span));
        }
    }

    if matches!(token.kind, Highlight::FunctionCall | Highlight::Function) {
        if let Some(summary) = docs::function(word) {
            return Some(Hover::new(docs::markdown("函数", word, summary)).range(span));
        }
    }

    None
}

impl HoverProvider for crate::Volt {
    fn hover(&mut self, doc: &Document, at: Position) -> Option<Hover> {
        hover(doc, at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Document {
        Document {
            path: "/project/views/index.volt".into(),
            language: "volt".into(),
            version: 1,
            text: text.into(),
        }
    }

    fn at(text: &str, needle: &str) -> Position {
        position(text, text.rfind(needle).unwrap())
    }

    #[test]
    fn documents_tags_filters_and_functions() {
        let text = "{% extends \"layout.volt\" %}{% block content %}{{ name|default('x') }}{{ partial('a') }}{% endblock %}";
        let d = doc(text);
        assert!(hover(&d, at(text, "extends"))
            .unwrap()
            .markdown
            .contains("Volt 标签"));
        assert!(hover(&d, at(text, "default"))
            .unwrap()
            .markdown
            .contains("Volt 过滤器"));
        assert!(hover(&d, at(text, "partial"))
            .unwrap()
            .markdown
            .contains("Volt 函数"));
        assert!(hover(&d, at(text, "name")).is_none());
    }

    #[test]
    fn ignores_html_and_comments() {
        let text = "<p>include</p>{# if #}{{ title }}";
        let d = doc(text);
        assert!(hover(&d, at(text, "include")).is_none());
        assert!(hover(&d, at(text, "if")).is_none());
    }
}

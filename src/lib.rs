//! Volt (Phalcon template engine) support for OpenIDEA.
//!
//! The IDE has no Volt grammar, so this plugin supplies one through the
//! `syntax-provider` export (highlighting, structure view, folding) and adds
//! completion, hover documentation, diagnostics and quick fixes.

mod checks;
mod complete;
mod docs;
mod hover;
mod lexer;

use openidea_plugin::diagnostics::{DiagnosticsProvider, Document};
use openidea_plugin::providers::{CodeAction, CompletionItem, Providers};
use openidea_plugin::syntax::{Fold, FoldKind, Symbol, SymbolKind, SyntaxProvider, Token};
use openidea_plugin::text::position;
use openidea_plugin::{
    register_plugin, Diagnostic, Error, Invocation, Plugin, Position, Range as EditorRange,
    TextEdit,
};

const MAX_SYNTAX_BYTES: usize = 256 << 10;
const MAX_SYNTAX_TOKENS: usize = 16_384;
const MAX_STRUCTURE_TAGS: usize = 4_096;
const MAX_DIAGNOSTIC_BYTES: usize = 1 << 20;

#[derive(Default)]
pub struct Volt;

impl Plugin for Volt {
    fn run_command(
        &mut self,
        id: &str,
        _ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        Err(Error::NotFound(format!("command {id}")))
    }
}

impl SyntaxProvider for Volt {
    fn highlights(&mut self, language: &str, text: &str) -> Vec<Token> {
        if language != "volt" || text.len() > MAX_SYNTAX_BYTES {
            return Vec::new();
        }
        let mut tokens = lexer::lex(text).tokens;
        tokens.truncate(MAX_SYNTAX_TOKENS);
        tokens
    }

    fn outline(&mut self, language: &str, text: &str) -> Vec<Symbol> {
        if language != "volt" {
            return Vec::new();
        }
        structure(text).0
    }

    fn folding(&mut self, language: &str, text: &str) -> Vec<Fold> {
        if language != "volt" {
            return Vec::new();
        }
        structure(text).1
    }
}

impl Providers for Volt {
    fn completion(
        &mut self,
        doc: &Document,
        at: Position,
        _trigger: Option<&str>,
    ) -> Vec<CompletionItem> {
        complete::completion(doc, at)
    }

    fn code_actions(&mut self, doc: &Document, selection: EditorRange) -> Vec<CodeAction> {
        if doc.language != "volt" || doc.text.len() > MAX_DIAGNOSTIC_BYTES {
            return Vec::new();
        }

        checks::check(&doc.text)
            .into_iter()
            .filter_map(|finding| {
                let fix = finding.fix?;
                let start_line = position(&doc.text, finding.range.start).line;
                let end_line = position(&doc.text, finding.range.end).line;
                if end_line < selection.start.line || start_line > selection.end.line {
                    return None;
                }
                let at = position(&doc.text, fix.at);
                Some(CodeAction {
                    title: fix.title,
                    kind: Some("quickfix".into()),
                    preferred: true,
                    edits: vec![(
                        doc.path.clone(),
                        vec![TextEdit {
                            range: EditorRange::new(at, at),
                            text: fix.text,
                        }],
                    )],
                    data: None,
                })
            })
            .take(32)
            .collect()
    }
}

impl DiagnosticsProvider for Volt {
    fn diagnostics(&mut self, doc: &Document) -> Vec<Diagnostic> {
        if doc.language != "volt" || doc.text.len() > MAX_DIAGNOSTIC_BYTES {
            return Vec::new();
        }
        checks::diagnostics(&doc.text, &checks::check(&doc.text))
    }
}

fn structure(text: &str) -> (Vec<Symbol>, Vec<Fold>) {
    if text.len() > MAX_SYNTAX_BYTES {
        return (Vec::new(), Vec::new());
    }
    let lexed = lexer::lex(text);
    if lexed.tags.len() > MAX_STRUCTURE_TAGS {
        return (Vec::new(), Vec::new());
    }

    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let line_at = |at: usize| (line_starts.partition_point(|start| *start <= at) - 1) as u32;

    let mut symbols: Vec<Symbol> = Vec::new();
    let mut folds: Vec<Fold> = Vec::new();
    // Open paired tags: name, tag start, and the symbol they own, if any.
    let mut open: Vec<(&str, usize, Option<usize>)> = Vec::new();

    for tag in &lexed.tags {
        if let Some(base) = lexer::paired_base(&tag.name) {
            let Some(at) = open.iter().rposition(|(name, _, _)| *name == base) else {
                continue;
            };
            let (_, start, symbol) = open[at];
            open.truncate(at);

            let (start_line, end_line) = (line_at(start), line_at(tag.range.start));
            if end_line > start_line {
                folds.push(Fold {
                    start_line,
                    end_line,
                    kind: FoldKind::Region,
                });
            }
            if let Some(symbol) = symbol {
                if let Some(symbol) = symbols.get_mut(symbol) {
                    symbol.range.end = tag.range.end;
                }
            }
            continue;
        }

        let kind = match tag.name.as_str() {
            "block" => Some(SymbolKind::Field),
            "macro" => Some(SymbolKind::Function),
            _ => None,
        };
        let symbol = kind.zip(tag.argument.clone()).map(|(kind, name_range)| {
            let parent = open.iter().rev().find_map(|(_, _, symbol)| *symbol);
            symbols.push(Symbol {
                name: text[name_range.clone()].to_owned(),
                detail: Some(tag.name.clone()),
                kind,
                range: tag.range.clone(),
                name_range,
                parent,
            });
            symbols.len() - 1
        });

        if tag.paired {
            open.push((tag.name.as_str(), tag.range.start, symbol));
        }
    }

    for comment in &lexed.comments {
        let (start, end) = (
            line_at(comment.start),
            line_at(comment.end.saturating_sub(1)),
        );
        if end > start {
            folds.push(Fold {
                start_line: start,
                end_line: end,
                kind: FoldKind::Comment,
            });
        }
    }

    symbols.truncate(2_048);
    folds.sort_by_key(|fold| (fold.start_line, fold.end_line));
    folds.dedup();
    (symbols, folds)
}

register_plugin!(Volt, providers, diagnostics, hover, syntax);

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{% extends "layouts/base.volt" %}
{% block content %}
    <h1>{{ title|upper }}</h1>
    {% for item in items %}
        {% if item.active %}
            {% include "partials/card.volt" with {"item": item} %}
        {% endif %}
    {% endfor %}
{% endblock %}
{% macro badge(text) %}
    <span>{{ text }}</span>
{% endmacro %}
"#;

    #[test]
    fn outlines_blocks_and_macros_with_parents() {
        let (symbols, _) = structure(SAMPLE);
        let names: Vec<_> = symbols.iter().map(|s| (s.name.as_str(), s.kind)).collect();
        assert_eq!(
            names,
            [
                ("content", SymbolKind::Field),
                ("badge", SymbolKind::Function)
            ]
        );
        assert!(symbols.iter().all(|s| s.parent.is_none()));
        assert!(SAMPLE[symbols[0].range.clone()].ends_with("{% endblock %}"));
    }

    #[test]
    fn folds_paired_tags() {
        let (_, folds) = structure(SAMPLE);
        let block = SAMPLE[..SAMPLE.find("{% block").unwrap()]
            .matches('\n')
            .count() as u32;
        assert!(folds
            .iter()
            .any(|f| f.kind == FoldKind::Region && f.start_line == block));
    }

    #[test]
    fn diagnostics_and_code_actions_are_wired() {
        let mut volt = Volt;
        let doc = Document {
            path: "/project/views/index.volt".into(),
            language: "volt".into(),
            version: 1,
            text: "{% if user %}<p>{{ user.name }}</p>\n".into(),
        };
        let diagnostics = volt.diagnostics(&doc);
        assert!(diagnostics
            .iter()
            .any(|d| d.code.as_deref() == Some(checks::UNCLOSED_TAG)));
        let actions = volt.code_actions(
            &doc,
            EditorRange::new(Position::new(0, 0), Position::new(0, 10)),
        );
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].title, "插入 {% endif %}");
    }

    #[test]
    fn bundled_sample_is_clean() {
        let text = include_str!("../samples/index.volt");
        let findings = checks::check(text);
        assert!(findings.is_empty(), "{findings:#?}");
    }

    #[test]
    fn editor_providers_survive_escaped_unicode_and_truncated_strings() {
        let texts = [
            r"{{ 'C:\目录\index.volt' }}",
            r"<script>const p = 'C:\目录\index.volt';</script>",
            r"<style>p::after { content: 'C:\目录'; }</style>",
            "{{ 'trailing\\",
            "{% if 'abc %}x{% endif %}",
        ];
        let mut volt = Volt;
        for text in texts {
            let _ = volt.highlights("volt", text);
            let doc = Document {
                path: "/project/views/index.volt".into(),
                language: "volt".into(),
                version: 1,
                text: text.into(),
            };
            let _ = volt.diagnostics(&doc);
        }
    }

    #[test]
    fn syntax_rejects_other_languages() {
        let mut volt = Volt;
        assert!(volt.highlights("php", "{% if a %}").is_empty());
        assert!(volt.folding("php", "{% if a %}\n{% endif %}").is_empty());
    }
}

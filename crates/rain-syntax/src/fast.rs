//! Bounded Rune highlighting for the diff view's independently cached chunks.

use std::cell::Cell;

use super::{Carry, Open};
use rune_kit::syntax::{Highlight, Highlighter, Paint, Syntax};

/// When carrying state across lines, lex one extra digit to detect an open
/// comment or string, even after blank lines. Exclude it from visible spans.
pub(super) fn scan(lang: &str, code: &str, from: Option<&Carry>) -> (Vec<Highlight>, Carry) {
    // Rune treats these historical aliases as auto-detected code.
    let lower = super::lowercase(lang);
    let lang = match lower.as_ref() {
        "python3" | "py3" | "pyi" => "python",
        "xhtml" => "html",
        "postgres" | "postgresql" | "mysql" | "sqlite" => "sql",
        lang => lang,
    };
    let probe = code.ends_with('\n');
    let Some(from) = from.filter(|from| probe || !from.opener().is_empty()) else {
        return (tokens(lang, code, code.len()).0, Carry::default());
    };
    let open = from.opener();
    // One bounded buffer per highlighting thread. Taking it leaves recursive calls independent.
    thread_local! { static SOURCE: Cell<String> = const { Cell::new(String::new()) }; }
    let mut source = SOURCE.take();
    source.clear();
    source.reserve(open.len() + code.len() + usize::from(probe));
    source.push_str(open);
    source.push_str(code);
    let end = source.len();
    if probe {
        source.push('0');
    }
    let (out, continuation) = tokens(lang, &source, end);
    let carry = match continuation {
        Some(o) if o == open => from.clone(),
        Some(o) => Carry(Some(std::sync::Arc::new(Open::Scan(o.into())))),
        None => Carry::default(),
    };
    SOURCE.set(source);
    (out, carry)
}

fn tokens<'a>(lang: &str, source: &'a str, end: usize) -> (Vec<Highlight>, Option<&'a str>) {
    let code = &source[..end];
    let spans = Highlighter::builtin().highlight(Some(lang), source);
    let mut out = Vec::with_capacity(spans.len());
    for (range, paint) in spans.iter() {
        if range.start >= code.len() {
            return (out, opener(lang, code, &spans, *paint));
        }
        let mut r = range.clone();
        // Retain Rain's byte coverage for multi-line comments and literals.
        if matches!(paint, Paint::Kind(Syntax::String | Syntax::Comment)) {
            // The lexer attaches inter-token spacing to the previous token.
            let body = code[r.clone()].trim_end();
            if *paint == Paint::Kind(Syntax::Comment) && (body.ends_with("*/") || body.ends_with("-->")) {
                r.end = r.start + body.len();
            }
            let tail = &code[r.end..];
            r.end += if tail.starts_with("\r\n") {
                2
            } else {
                usize::from(tail.starts_with('\n'))
            };
        }
        out.push((r, *paint));
    }
    (out, None)
}

fn opener<'a>(lang: &str, code: &'a str, spans: &[Highlight], paint: Paint) -> Option<&'a str> {
    match paint {
        Paint::Kind(Syntax::Comment) => {
            if !matches!(lang, "html" | "htm" | "xml" | "svg") {
                return Some("/*");
            }
            let open = spans.iter().rev().filter(|(_, p)| *p == paint).find_map(|(range, _)| {
                let t = code.get(range.clone())?.trim_start();
                if t.starts_with("<!--") {
                    return Some("<!--");
                }
                let before = &code[..range.start];
                let style = before.rfind("<style").filter(|i| before.rfind("<script").is_none_or(|j| j < *i));
                t.starts_with("/*")
                    .then_some(if style.is_some() { "<style>/*" } else { "<script>/*" })
            });
            Some(open.unwrap_or("<!--"))
        }
        Paint::Kind(Syntax::String) => {
            if matches!(
                lang,
                "js" | "javascript" | "jsx" | "mjs" | "cjs" | "ts" | "typescript" | "mts" | "cts" | "tsx"
            ) {
                return Some("`");
            }
            let mut checks = 8;
            for (range, _) in spans.iter().rev().filter(|(_, p)| *p == paint) {
                let Some(t) = code.get(range.clone()) else { continue };
                let b = t.as_bytes();
                let lead = b
                    .iter()
                    .take_while(|c| c.is_ascii_alphabetic() || matches!(c, b'#' | b'$' | b'@'))
                    .count();
                let Some(&q @ (b'"' | b'\'' | b'`')) = b.get(lead) else { continue };
                if range.start > 0 && code.as_bytes()[range.start - 1] == b'\n' {
                    if checks == 0 {
                        return None;
                    }
                    checks -= 1;
                    if inside_string(lang, &code[..range.start]) {
                        continue;
                    }
                }
                let triple = b.get(lead + 1) == Some(&q) && b.get(lead + 2) == Some(&q);
                return Some(&t[..lead + if triple { 3 } else { 1 }]);
            }
            None
        }
        _ => None,
    }
}

fn inside_string(lang: &str, prefix: &str) -> bool {
    let mut probe = String::with_capacity(prefix.len() + 1);
    probe.push_str(prefix);
    probe.push('0');
    let spans = Highlighter::builtin().highlight(Some(lang), &probe);
    spans
        .last()
        .is_some_and(|(range, paint)| range.end > prefix.len() && *paint == Paint::Kind(Syntax::String))
}

pub fn csharp(code: &str) -> Vec<Highlight> {
    scan("cs", super::capped(code), None).0
}

pub fn scss(code: &str) -> Vec<Highlight> {
    scan("scss", super::capped(code), None).0
}

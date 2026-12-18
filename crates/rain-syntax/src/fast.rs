//! Bounded Rune highlighting for the diff view's independently cached chunks.

use rune_kit::syntax::{Highlight, Highlighter, Paint, Syntax};

/// Rune returns tokens per line, excluding line endings. When a chunk ends on
/// a line boundary, lex a digit on the next line in the same pass. Its kind
/// tells us whether a comment or string continues, even after blank lines.
/// No probe bytes are returned or charged against the diff's source budget.
pub(super) fn scan<'a>(lang: &str, code: &'a str) -> (Vec<Highlight>, Option<&'a str>) {
    // Rune treats these historical aliases as auto-detected code.
    let lower = lang.to_ascii_lowercase();
    let lang = match lower.as_str() {
        "python3" | "py3" | "pyi" => "python",
        "xhtml" => "html",
        "postgres" | "postgresql" | "mysql" | "sqlite" => "sql",
        lang => lang,
    };
    let probe;
    let source = if code.ends_with('\n') {
        probe = [code, "0"].concat();
        &probe
    } else {
        code
    };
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
        Paint::Kind(Syntax::Comment) => Some(if matches!(lang, "html" | "htm" | "xml" | "svg") {
            "<!--"
        } else {
            "/*"
        }),
        Paint::Kind(Syntax::String) => {
            if matches!(
                lang,
                "js" | "javascript" | "jsx" | "mjs" | "cjs" | "ts" | "typescript" | "mts" | "cts" | "tsx"
            ) {
                return Some("`");
            }
            spans.iter().rev().filter(|(_, p)| *p == paint).find_map(|(range, _)| {
                let t = code.get(range.clone())?;
                let b = t.as_bytes();
                let lead = b
                    .iter()
                    .take(8)
                    .take_while(|c| c.is_ascii_alphabetic() || matches!(c, b'#' | b'$' | b'@'))
                    .count();
                let &q @ (b'"' | b'\'' | b'`') = b.get(lead)? else { return None };
                let triple = b.get(lead + 1) == Some(&q) && b.get(lead + 2) == Some(&q);
                Some(&t[..lead + if triple { 3 } else { 1 }])
            })
        }
        _ => None,
    }
}

pub fn csharp(code: &str) -> Vec<Highlight> {
    scan("cs", super::capped(code)).0
}

pub fn scss(code: &str) -> Vec<Highlight> {
    scan("scss", super::capped(code)).0
}

//! Build test files from two texts with Myers, or read a patch with Rain's in-memory parser.
//! Neither path runs a Git process.

#![allow(dead_code)]

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use rain_core::diff::{FileDiff, FileDiffBuilder, FileStatus, LineKind};
use rain_diffview::myers::{self, Op};

/// Lines of context around each change in a diff computed from texts, as `git diff` keeps.
const CONTEXT: u32 = 3;

/// The diff of `old` to `new`, a file at `path`, with three lines of context around each change.
/// Both texts stay with it, so every unchanged range between hunks can be expanded.
pub fn from_texts(path: &str, old: &str, new: &str) -> FileDiff {
    between(Some(path), Some(path), old, new)
}

/// [`from_texts`] for a rename (`old_path` differs), an added file (`old_path` `None`, `old`
/// empty) or a deleted one (`new_path` `None`, `new` empty).
pub fn between(old_path: Option<&str>, new_path: Option<&str>, old: &str, new: &str) -> FileDiff {
    let status = match (old_path, new_path) {
        (None, _) => FileStatus::Added,
        (_, None) => FileStatus::Deleted,
        (Some(a), Some(b)) if a != b => FileStatus::Renamed,
        _ => FileStatus::Modified,
    };
    let path = new_path.or(old_path).unwrap_or("");
    let mut b = FileDiffBuilder::new(0, path, status);
    if status == FileStatus::Renamed {
        b.file_mut().old_path = old_path.map(str::to_owned);
    }
    if old.contains('\0') || new.contains('\0') {
        b.file_mut().binary = true;
        return b.finish();
    }
    fn split(text: &str) -> Vec<&str> {
        text.split_terminator('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect()
    }
    let (a, c) = (split(old), split(new));
    let ends = |t: &str| !t.is_empty() && !t.ends_with('\n');
    hunks(&mut b, &a, &c, ends(old), ends(new));
    let mut f = b.finish();
    f.old_text = Some(Arc::from(old));
    f.new_text = Some(Arc::from(new));
    f
}

fn intern<'a>(s: &[&'a str], open: bool, ids: &mut HashMap<(&'a str, bool), u32>) -> Vec<u32> {
    let last = s.len();
    s.iter()
        .enumerate()
        .map(|(i, l)| {
            let key = (*l, i + 1 == last && open);
            let next = ids.len() as u32;
            *ids.entry(key).or_insert(next)
        })
        .collect()
}

fn hunks(b: &mut FileDiffBuilder, old: &[&str], new: &[&str], old_open: bool, new_open: bool) {
    let mut ids: HashMap<(&str, bool), u32> = HashMap::new();
    let ia = intern(old, old_open, &mut ids);
    let ib = intern(new, new_open, &mut ids);
    let ops = myers::diff(&ia, &ib);
    let mut changes: Vec<(Range<u32>, Range<u32>)> = Vec::new();
    let (mut i, mut j) = (0u32, 0u32);
    for op in &ops {
        match *op {
            Op::Equal { len, .. } => {
                i += len as u32;
                j += len as u32;
            }
            Op::Delete { len, .. } => {
                match changes.last_mut() {
                    Some(c) if c.0.end == i && c.1.end == j => c.0.end += len as u32,
                    _ => changes.push((i..i + len as u32, j..j)),
                }
                i += len as u32;
            }
            Op::Insert { len, .. } => {
                match changes.last_mut() {
                    Some(c) if c.0.end == i && c.1.end == j => c.1.end += len as u32,
                    _ => changes.push((i..i, j..j + len as u32)),
                }
                j += len as u32;
            }
        }
    }
    let (olen, nlen) = (old.len() as u32, new.len() as u32);
    for g in changes.chunk_by(|a, b| b.0.start - a.0.end <= 2 * CONTEXT) {
        let (first, last) = (&g[0], &g[g.len() - 1]);
        let start = first.0.start.saturating_sub(CONTEXT);
        let shift = first.0.start - start;
        let (os, ns) = (start, first.1.start - shift);
        let end_old = (last.0.end + CONTEXT).min(olen);
        let mut lines = Vec::new();
        let (mut i, mut j) = (os, ns);
        for c in g {
            while i < c.0.start {
                lines.push((LineKind::Context, i + 1, j + 1, old[i as usize]));
                i += 1;
                j += 1;
            }
            for n in c.0.clone() {
                lines.push((LineKind::Removed, n + 1, 0, old[n as usize]));
            }
            for n in c.1.clone() {
                lines.push((LineKind::Added, 0, n + 1, new[n as usize]));
            }
            i = c.0.end;
            j = c.1.end;
        }
        while i < end_old {
            lines.push((LineKind::Context, i + 1, j + 1, old[i as usize]));
            i += 1;
            j += 1;
        }
        let (oc, nc) = (i - os, j - ns);
        b.push_hunk(
            if oc == 0 { os } else { os + 1 },
            oc,
            if nc == 0 { ns } else { ns + 1 },
            nc,
            &section(old, os),
        );
        for (kind, o, n, text) in lines {
            b.push_line(kind, o, n, text);
            let eof = match kind {
                LineKind::Removed | LineKind::Context => o == olen && old_open,
                LineKind::Added => n == nlen && new_open,
            };
            if eof {
                b.mark_no_newline();
            }
        }
    }
}

/// The nearest line above 0-based line `before` that starts with a letter, `_` or `$`, as `git
/// diff` names a hunk by default.
fn section(s: &[&str], before: u32) -> String {
    (0..before.min(s.len() as u32))
        .rev()
        .take(2000)
        .map(|n| s[n as usize])
        .find(|l| l.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '$'))
        .map(|l| l.trim_end().chars().take(80).collect())
        .unwrap_or_default()
}

/// Parse a single-repository fixture using the same line numbers and paths as the app.
pub fn parse(patch: &str) -> Vec<FileDiff> {
    rain_git::parse_str(patch, 0).files
}

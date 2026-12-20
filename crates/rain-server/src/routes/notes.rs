//! `GET/POST /api/notes`, `DELETE /api/notes/:id`.

use std::cell::OnceCell;

use rain_comments::{add_notes, notes, ops, remove_note};
use rain_core::notes::OVERVIEW_NOTE_PREFIX;
use rain_core::{Anchor, AnchorState, Note, Session};
use serde_json::{Value, json};
use tiny_http::Method;

use super::events::push;
use crate::{Ctx, Reply, Req, error, json_reply, percent_decode, value};

pub(crate) fn route(ctx: &Ctx, r: &Req) -> Option<Reply> {
    let repo = r.repo();
    Some(match (r.method, r.path) {
        (Method::Get, "/api/notes") => {
            let file = r.query.get("filePath").filter(|p| !p.is_empty()).map(|p| {
                let p = rain_core::paths::normalize(p);
                repo.map_or(p.clone(), |r| rain_core::paths::join(r, &p))
            });
            json_reply(200, rain_comments::notes_json_string(&ctx.shared.lock(), repo, file.as_deref()))
        }
        (Method::Post, "/api/notes") => post_notes(ctx, repo, r.flag("replace"), r.body),
        (Method::Delete, p) if p.starts_with("/api/notes/") => delete_note(ctx, &percent_decode(&p["/api/notes/".len()..])),
        _ => return None,
    })
}

fn post_notes(ctx: &Ctx, repo: Option<&str>, replace: bool, body: &str) -> Reply {
    let parsed = serde_json::from_str::<Value>(body)
        .map_err(|_| "Invalid note JSON".to_owned())
        .and_then(notes::from_value);
    let incoming = match parsed {
        Ok(n) => n,
        Err(e) => return error(400, &e),
    };
    let author = incoming.first().and_then(|n| n.author.clone());
    let mut s = ctx.shared.lock();
    let r = add_notes(&mut s, incoming, repo.unwrap_or(""), replace);
    let mut saved = None;
    if r.changed {
        if ctx.shared.has_excerpt_source() {
            rain_comments::snapshot_notes(&mut s, &|r, p, a| ctx.shared.excerpt(r, p, a));
        }
        rain_comments::ops::reanchor_targets(&mut s);
        saved = ctx.save(&s);
    }
    let published: std::collections::HashSet<_> = r.ids.iter().collect();
    let warnings = intent_warnings(ctx, &s, |n| published.contains(&n.id));
    let version = s.notes_version;
    drop(s);
    ctx.write(saved);
    if r.changed {
        push(
            ctx,
            rain_core::EventKind::Notes,
            author,
            None,
            json!({ "ids": r.ids, "notesVersion": version }),
        );
        ctx.shared.notify();
    }
    value(
        200,
        &json!({ "success": true, "changed": r.changed, "count": r.count, "ids": r.ids, "notesVersion": version, "warnings": warnings }),
    )
}

fn delete_note(ctx: &Ctx, id: &str) -> Reply {
    if id.starts_with(OVERVIEW_NOTE_PREFIX) {
        return error(409, &format!("Note {id} comes from the overview; push a new overview to change it"));
    }
    let mut s = ctx.shared.lock();
    if !remove_note(&mut s, id) {
        return error(404, &format!("Note not found: {id}"));
    }
    rain_comments::ops::reanchor_targets(&mut s);
    let saved = ctx.save(&s);
    let version = s.notes_version;
    drop(s);
    ctx.write(saved);
    push(
        ctx,
        rain_core::EventKind::Notes,
        None,
        None,
        json!({ "removed": id, "notesVersion": version }),
    );
    ctx.shared.notify();
    value(200, &json!({ "success": true, "id": id, "notesVersion": version }))
}

/// Advise on published line notes at write time, off the UI thread.
pub(super) fn intent_warnings(ctx: &Ctx, s: &Session, published: impl Fn(&Note) -> bool) -> Vec<String> {
    let mut warnings = Vec::new();
    let sole = ops::sole_repo(s);
    let mut overview = s.overview.as_ref().map(notes::from_overview).unwrap_or_default();
    // Overview paths always include the repository. Session paths store it separately.
    for note in &mut overview {
        let (repo, path) = rain_core::paths::split_repo_path(&note.file_path);
        note.repo = repo.to_owned();
        note.file_path = path.to_owned();
    }
    let placed = |state| matches!(state, AnchorState::Placed | AnchorState::Moved);
    let all: Vec<_> = s
        .notes
        .iter()
        .chain(&overview)
        .filter(|n| placed(n.anchor_state))
        .map(|n| (n, OnceCell::new()))
        .collect();
    for (note, edges) in all.iter().filter(|(n, _)| published(n)) {
        let Some(anchor) = note.anchor else { continue };
        let (start, end) = anchor.lines();
        let overlaps = |repo: &str, path: &str, other: Anchor| {
            let (a, b) = other.lines();
            if anchor.side() != other.side() || a > end || start > b {
                return false;
            }
            (path == note.file_path && ops::same_repo(sole, repo, &note.repo))
                || (repo.is_empty() && path.strip_prefix(&note.repo).and_then(|s| s.strip_prefix('/')) == Some(&note.file_path))
        };
        if words_in(&note.body).take(MIN_WORDS).count() < MIN_WORDS {
            continue;
        }
        let repeated = |text: &str| near_copy(&note.body, text);
        let duplicate = all.iter().find(|(other, cached)| {
            if !other.anchor.is_some_and(|a| overlaps(&other.repo, &other.file_path, a)) || other.id == note.id {
                return false;
            }
            let left = edges.get_or_init(|| edge_words(&note.body));
            let right = cached.get_or_init(|| edge_words(&other.body));
            left.iter()
                .zip(right)
                .all(|(a, b)| a.iter().any(|w| w.eq_ignore_ascii_case(b[0])) || b[1..].iter().any(|w| w.eq_ignore_ascii_case(a[0])))
                && repeated(&other.body)
        });
        let reason = if let Some((other, _)) = duplicate {
            format!("note {}", other.id)
        } else if let Some(thread) = s.threads.iter().find(|t| {
            placed(t.placement())
                && overlaps(&t.repo, &t.file_path, t.anchor)
                && t.messages.iter().any(|m| {
                    let body = rain_core::comments::parse_prefix(&m.body).map_or(m.body.as_str(), |p| p.rest);
                    repeated(body)
                })
        }) {
            format!("thread {}", thread.id)
        } else {
            // An overview range can span an entire file. Only fetch the line where the
            // note appears and its immediate neighbours, even for very large ranges.
            let current = if note.is_overview() {
                ctx.shared.excerpt(
                    &note.repo,
                    &note.file_path,
                    &Anchor::Line {
                        side: anchor.side(),
                        line: end,
                    },
                )
            } else {
                None
            };
            let Some(snapshot) = current.as_ref().or(note.code_snapshot.as_ref()) else {
                continue;
            };
            let mut lines = snapshot
                .before
                .iter()
                .map(String::as_str)
                .chain(snapshot.content.lines().take(5))
                .chain(snapshot.after.iter().map(String::as_str));
            if !lines.any(|l| repeated(l) || l.split_once("//").is_some_and(|(_, text)| repeated(text))) {
                continue;
            }
            "nearby source text".to_owned()
        };
        warnings.push(format!(
            "Intent note {} repeats {reason}. Explain a hidden constraint or omit the note.",
            note.id
        ));
    }
    warnings
}

const MIN_WORDS: usize = 6;

/// Two insertions can shift the first and last words at most two places inward.
fn edge_words(text: &str) -> [[&str; 3]; 2] {
    let mut words = words_in(text);
    [
        std::array::from_fn(|_| words.next().unwrap_or_default()),
        std::array::from_fn(|_| words.next_back().unwrap_or_default()),
    ]
}

fn near_copy(note: &str, source: &str) -> bool {
    let mut a = words_in(note).peekable();
    let mut b = words_in(source).peekable();
    let mut matched = 0;
    while a.peek().zip(b.peek()).is_some_and(|(x, y)| x.eq_ignore_ascii_case(y)) {
        a.next();
        b.next();
        matched += 1;
    }
    with_insertions(a.clone(), b.clone(), matched) || with_insertions(b, a, matched)
}

/// Match the rest in order, allowing two extra words at most and only one per four matches.
fn with_insertions<'a>(longer: impl Iterator<Item = &'a str>, mut shorter: impl Iterator<Item = &'a str>, mut matched: usize) -> bool {
    let mut next = shorter.next();
    let mut extra = 0;
    for word in longer {
        if next.is_some_and(|w| w.eq_ignore_ascii_case(word)) {
            matched += 1;
            next = shorter.next();
        } else if extra < 2 {
            extra += 1;
        } else {
            return false;
        }
    }
    next.is_none() && matched >= MIN_WORDS && matched >= 4 * extra
}

fn words_in(text: &str) -> impl DoubleEndedIterator<Item = &str> + Clone {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

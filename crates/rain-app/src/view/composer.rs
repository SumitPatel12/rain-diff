//! Comment and Question editors under code lines and on artifacts.

use rain_comments::{Composer, ComposerMode};
use rain_core::{Draft, ThreadKind};
use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_kit::{Kit, Markdown};

use super::ui::{Activate, outline};
use crate::app::App;

const PANEL_W: f32 = 640.0;

/// Show the selected line range or the name of the discussion target.
fn title(s: &App) -> String {
    if let Some(a) = &s.composer_ui.artifact {
        return a.title.clone();
    }
    match &s.composer {
        Some(c) => match c.anchor.lines() {
            (a, b) if a == b => format!("on line {a}"),
            (a, b) => format!("on lines {a}–{b}"),
        },
        None => String::new(),
    }
}

fn wired(s: &App, k: &Kit) -> El {
    let expanded = s.composer_ui.expanded;
    let (min_rows, max_rows) = if expanded { (9, 18) } else { (3, 12) };
    let diff = s.active();
    let field_room = if s.composer.is_some() && diff.viewport_height() > 0.0 {
        // Reserve room for the sticky header, a code line, controls and the optional code quote.
        let quote_room = if s.composer.as_ref().is_some_and(|c| !c.preview.is_empty()) {
            88.0
        } else {
            0.0
        };
        (diff.viewport_height() - diff.metrics().header - diff.metrics().line - quote_room - 108.0).max(70.0)
    } else {
        380.0
    };
    let rows_that_fit = (field_room / 18.0) as usize;
    let max_rows = max_rows.min(rows_that_fit);
    let mut editor = Composer::new(&s.composer_edit, |s: &mut App| &mut s.composer_edit)
        .anchor_label(title(s))
        .rows(min_rows.min(max_rows), max_rows)
        .on_submit(|s: &mut App, body: String, _: &mut Tx| s.submit_composer(body))
        .on_cancel(|s: &mut App, _: &mut Tx| s.cancel_composer())
        .on_escape(|s: &mut App, _: &mut Tx| s.keep_composer_draft())
        .on_empty(|s: &mut App, _: &mut Tx| s.nothing_to_send())
        .expandable(expanded, |s: &mut App, _: &mut Tx| s.toggle_composer_expansion())
        .look(super::diff::card_look(k));
    if expanded {
        editor = editor.markdown_preview(
            col()
                .key("composer-preview")
                .role("region")
                .label("Markdown preview")
                .gap(6.0)
                .padding(8.0)
                .max_h(field_room.min(220.0))
                .scroll(ScrollSpec { stick_bottom: false })
                .radius(k.radius.md)
                .fill(k.c.layer_02)
                .child(text("Preview").font(k.ty.small_medium).color(k.c.text_faint))
                .child(Markdown::new(preview_text(s)).build(k)),
        );
    }
    if let Some(c) = &s.composer {
        if !c.preview.is_empty() {
            editor = editor.preview(c.preview.clone());
        }
        if c.edit_of.is_some() {
            return editor
                .placeholder(format!(
                    "Edit the message… ({} to save, Esc to cancel)",
                    crate::keys::SUBMIT_SHORTCUT
                ))
                .build(k);
        }
        editor = editor.on_suggest(|s: &mut App, _: &mut Tx| s.insert_suggestion());
    }
    editor
        .mode(s.composer_ui.mode)
        .kind(s.composer_ui.kind, s.composer_ui.blocking)
        .on_mode(|s: &mut App, m: ComposerMode, _: &mut Tx| s.set_composer_mode(m))
        .on_kind(|s: &mut App, kd: ThreadKind, _: &mut Tx| s.set_composer_kind(kd))
        .on_blocking(|s: &mut App, _: &mut Tx| s.toggle_composer_blocking())
        .kind_menu(s.composer_ui.kind_menu, |s: &mut App, _: &mut Tx| {
            s.composer_ui.kind_menu = !s.composer_ui.kind_menu;
        })
        .build(k)
}

pub(super) fn inline(s: &App, k: &Kit) -> El {
    wired(s, k).on_layout_tx(|s: &mut App, rect, tx| s.composer_laid_out(rect, tx))
}

/// Previews the saved draft and offers actions to resume or discard it at its exact anchor.
pub(super) fn draft_mark(d: &Draft, file: usize, k: &Kit) -> El {
    let anchor = d.anchor;
    let (repo, path) = (d.repo.clone(), d.file_path.clone());
    let first = rain_comments::label::first_sentence(&d.text, 90);
    let what = if d.kind == Some(ThreadKind::Question) {
        "Draft question"
    } else {
        "Draft"
    };
    row()
        .key("draft")
        .role("note")
        .label(what)
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .px(8.0)
        .py(4.0)
        .radius(k.radius.md)
        .border(1.0, k.c.border_strong)
        .border_dash(2.0, 3.0)
        .center_y()
        .justify_end()
        .child(
            row()
                .min_w(144.0)
                .grow(1.0)
                .gap(8.0)
                .center_y()
                .child(text(what).font(k.ty.small_medium).color(k.c.text_muted))
                .child(text(first).font(k.ty.small).color(k.c.text_base).truncate().grow(1.0).shrink()),
        )
        .child(
            row()
                .gap(8.0)
                .child(outline("resume-draft", "Resume", None, 22.0, k).on_activate_tx(move |s, tx| s.resume_draft(file, anchor, tx)))
                .child(
                    outline("discard-draft", "Discard", None, 22.0, k)
                        .preserve_focus_on_press(true)
                        .on_activate(move |s| s.discard_draft(&repo, &path, anchor)),
                ),
        )
}

/// The composer overlay for artifacts that do not have an inline surface.
pub(super) fn composer(s: &App, k: &Kit) -> Option<El> {
    s.composer_ui.artifact.as_ref()?;
    let width = PANEL_W.min((s.window_width - 16.0).max(0.0));
    let x = (s.window_width - width) / 2.0;
    let panel = col()
        .key("overlay-composer")
        .role("dialog")
        .label("Composer")
        .w(width)
        .padding(8.0)
        .radius(k.radius.lg)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_base)
        .clip_rounded(k.radius.lg)
        .on_press(|_: &mut App| {})
        .child(wired(s, k));
    let panel = k.elevate(panel, &k.elevation.overlay).absolute(x, 24.0);
    Some(col().key("composer-layer").w_full().h_full().pt(super::TOOLBAR_HEIGHT).child(panel))
}

fn preview_text(s: &App) -> String {
    let t = s.composer_edit.text.trim();
    if t.is_empty() {
        return "_Nothing to preview yet._".to_owned();
    }
    if !t.contains("```suggestion") {
        return t.to_owned();
    }
    let snap = s
        .composer
        .as_ref()
        .and_then(|c| {
            s.diff
                .files()
                .get(c.file)
                .and_then(|f| rain_comments::ops::anchor_text(f, &c.anchor))
        })
        .map(|content| rain_core::CodeSnapshot {
            content,
            ..rain_core::CodeSnapshot::default()
        });
    rain_comments::ui::display_body(t, snap.as_ref())
}

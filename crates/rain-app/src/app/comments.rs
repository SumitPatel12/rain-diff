//! Threads: the composer, replies, dispositions, card actions, copying, and the annotations
//! that place threads, notes, drafts and the composer on their lines.

use rain_comments::ui::mentions_claude;
use rain_comments::{CardAction, ComposerMode, ops};
use rain_core::{Anchor, AnchorState, Disposition, Draft, EventKind, TargetKind, Thread, ThreadKind};
use rain_diffview::{Annotation, LineRange, LineRef, SCROLL_KEY};
use rune::{TextEdit, Tx};
use serde_json::json;

use super::conversation::{ToastAction, UNDO_DELETE_FOR};
use super::{App, ComposerState, Overlay};

/// What Ask puts in an empty reply box.
const ASK_SEED: &str = "@claude ";

impl App {
    pub fn rebuild_annotations(&mut self) {
        let mut all: Vec<(usize, Anchor, String)> = Vec::new();
        self.unplaced.clear();
        if let Some(c) = &self.composer {
            all.push((c.file, c.anchor, "composer".into()));
        }
        for t in &self.mirror.threads {
            let Some(f) = self.file_of_thread(t) else { continue };
            if self.tour.hidden.contains(&t.id) {
                continue;
            }
            let shown = self.diff.files().get(f).is_some_and(|file| {
                let (first, last) = t.anchor.lines();
                [first, last].iter().all(|&n| ops::line_index(file, t.anchor.side(), n).is_some())
            });
            if !t.outdated && shown {
                let annotation = (f, t.anchor, t.id.clone());
                if self.composer_ui.posted.as_ref().is_some_and(|p| p.id == t.id) {
                    all.insert(usize::from(self.composer.is_some()), annotation);
                } else {
                    all.push(annotation);
                }
                continue;
            }
            self.unplaced.entry(f).or_default().push(t.id.clone());
            // Off the hunks, it still sits on its line, drawn once expanding opens that line.
            if on_its_line(t) {
                all.push((f, t.anchor, t.id.clone()));
            }
        }
        all.extend(self.note_annotations());
        all.extend(self.draft_annotations());
        let main: Vec<Annotation> = all.iter().map(|(f, a, id)| Annotation::new(*f, *a, id.clone())).collect();
        self.diff.set_annotations(main);
        for v in self.subsets_mut() {
            let local: Vec<Annotation> = all
                .iter()
                .filter_map(|(f, a, id)| v.files.iter().position(|g| g == f).map(|l| Annotation::new(l, *a, id.clone())))
                .collect();
            v.diff.set_annotations(local);
        }
    }

    /// File `g`'s threads for its outside-the-diff strip: the unplaced ones, less those whose
    /// line the diff on screen shows now that the context around it is open.
    pub fn strip_threads(&self, g: usize) -> Vec<&Thread> {
        let Some(ids) = self.unplaced.get(&g) else { return Vec::new() };
        let local = self.local(g);
        ids.iter()
            .filter_map(|id| ops::thread(&self.mirror, id))
            .filter(|t| {
                let at = LineRef::new(t.anchor.side(), t.anchor.end_line());
                !(on_its_line(t) && local.is_some_and(|l| self.active().shows_line(l, at)))
            })
            .collect()
    }

    /// A strip badge's press: unfolds thread `id` and, for one that sits on a line, opens the
    /// context around that line and goes there.
    pub fn show_off_diff(&mut self, id: &str, tx: &mut Tx) {
        self.unfold(id);
        let Some(t) = ops::thread(&self.mirror, id).filter(|t| on_its_line(t)).cloned() else {
            return;
        };
        let Some(l) = self.file_of_thread(&t).and_then(|g| self.local(g)) else {
            return;
        };
        let at = LineRef::new(t.anchor.side(), t.anchor.end_line());
        if self.active_mut().reveal_line(l, at) && self.active().needs_texts(l) {
            self.fetch_texts(l);
        }
        self.goto_thread(id, tx);
    }

    /// Unsent drafts on their lines (drawn where the diff shows them), except the one the open
    /// composer is editing.
    fn draft_annotations(&self) -> Vec<(usize, Anchor, String)> {
        let open = self.composer.as_ref().map(|c| (c.file, c.anchor));
        self.mirror
            .drafts
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let g = self.file_of_draft(d)?;
                (open != Some((g, d.anchor))).then(|| (g, d.anchor, format!("{}{i}", App::DRAFT_PREFIX)))
            })
            .collect()
    }

    fn file_of_draft(&self, d: &Draft) -> Option<usize> {
        if d.target.is_some() {
            return None;
        }
        let repo = match (d.repo.as_str(), self.repos.as_slice()) {
            ("", [repo]) => repo.id.as_str(),
            ("", [_, _, ..]) => return None,
            (repo, _) => repo,
        };
        let file = if repo.is_empty() {
            self.index_of(&d.file_path)
        } else {
            self.index_of(&rain_core::paths::join(repo, &d.file_path))
        }?;
        (self.diff.files()[file].path == d.file_path).then_some(file)
    }

    fn code_draft(&self, file: usize, anchor: Anchor) -> Option<&Draft> {
        self.mirror
            .drafts
            .iter()
            .find(|d| d.anchor == anchor && self.file_of_draft(d) == Some(file))
    }

    /// `c`: opens the composer for the selection or cursor line, resuming an exact match.
    pub fn comment(&mut self, tx: &mut Tx) {
        self.leave_posted_line();
        self.comment_in(ComposerMode::Comment, tx);
    }

    /// Return the full-list file index, anchor and selected text for a new comment. Line selections have no text preview.
    pub(super) fn comment_selection(&self) -> Option<(usize, Anchor, &str)> {
        let a = self.active();
        let (file, anchor, preview) = match a.span_selection() {
            Some(sp) => (self.global(sp.file), sp.anchor(), sp.text.as_str()),
            None => {
                let lines = a.selection()?;
                (self.global(lines.file), lines.anchor(), "")
            }
        };
        (self.composer_ui.sel.copy_only != Some((file, anchor))).then_some((file, anchor, preview))
    }

    pub(crate) fn comment_in(&mut self, mode: ComposerMode, tx: &mut Tx) {
        let pick = self.comment_selection().or_else(|| {
            let (f, at) = self.active().cursor()?;
            Some((self.global(f), LineRange::line(f, at).anchor(), ""))
        });
        match pick {
            Some((g, anchor, preview)) => {
                let preview = preview.to_owned();
                self.reset_composer_ui(mode);
                self.open_composer(g, anchor, preview, None, tx);
            }
            None => {
                let key = if mode == ComposerMode::Question { "?" } else { "c" };
                self.status = format!("Put the cursor on a line (j/k), select lines or text, then press {key}");
            }
        }
    }

    pub(crate) fn reset_composer_ui(&mut self, mode: ComposerMode) {
        if self.composer.is_some() || self.composer_ui.artifact.is_some() {
            self.keep_composer_draft();
        }
        self.composer_ui.mode = mode;
        self.composer_ui.kind = ThreadKind::Comment;
        self.composer_ui.blocking = false;
        self.composer_ui.kind_menu = false;
        self.composer_ui.expanded = false;
        self.composer_ui.height = None;
    }

    /// The gutter's Comment and Ask buttons, retaining a text span when pressed on it.
    pub fn comment_on(&mut self, lines: LineRange, mode: ComposerMode, tx: &mut Tx) {
        let (anchor, quote) = self
            .active()
            .span_selection()
            .filter(|span| {
                span.file == lines.file && span.side == lines.start.side && (span.start_line..=span.end_line).contains(&lines.start.line)
            })
            .map_or_else(|| (lines.anchor(), String::new()), |span| (span.anchor(), span.text.clone()));
        let file = self.global(lines.file);
        self.reset_composer_ui(mode);
        self.open_composer(file, anchor, quote, None, tx);
    }

    /// Opens the draft at `anchor` in the given file, independently of the cursor and selection.
    pub(crate) fn resume_draft(&mut self, file: usize, anchor: Anchor, tx: &mut Tx) {
        if self.local(file).is_none() || self.code_draft(file, anchor).is_none() {
            return;
        }
        let preview = if matches!(anchor, Anchor::Span { .. }) {
            ops::anchor_text(&self.diff.files()[file], &anchor).unwrap_or_default()
        } else {
            String::new()
        };
        self.reset_composer_ui(ComposerMode::Comment);
        self.open_composer(file, anchor, preview, None, tx);
    }

    /// Whether thread `t` sits on a diff line, where folding sends it to the gutter.
    pub fn folds_to_gutter(&self, t: &Thread) -> bool {
        !t.is_artifact() && t.placement() != AnchorState::Orphaned && self.file_of_thread(t).is_some()
    }

    /// Folds `id` (a thread, or `note:<id>`) into the gutter, or unfolds it.
    pub fn toggle_fold(&mut self, id: &str) {
        if !self.folded.remove(id) {
            self.folded.insert(id.to_owned());
        }
        self.drop_hidden_reply();
    }

    /// A reply box whose card is gone, folded or collapsed lets go of the keyboard, as Esc does.
    pub(crate) fn drop_hidden_reply(&mut self) {
        let Some(id) = &self.reply_to else { return };
        let shown = ops::thread(&self.mirror, id)
            .is_some_and(|t| !self.folded.contains(id) && (self.folds_to_gutter(t) || self.expanded.contains(id)));
        if !shown {
            self.keep_reply_draft();
        }
    }

    pub fn is_folded(&self, id: &str) -> bool {
        self.folded.contains(id)
    }

    /// A gutter mark's press: unfolds `id` and focuses its thread.
    pub fn unfold(&mut self, id: &str) {
        self.folded.remove(id);
        if ops::thread(&self.mirror, id).is_some() {
            self.focused_thread = Some(id.to_owned());
            self.expanded.insert(id.to_owned());
        }
    }

    /// Place the editor after the anchor's last line. New comments resume the draft
    /// for this exact selection. Edits start from the message supplied by the caller.
    pub fn open_composer(&mut self, file: usize, anchor: Anchor, preview: String, edit_of: Option<(String, String)>, tx: &mut Tx) {
        let draft = if edit_of.is_none() {
            self.code_draft(file, anchor).map(|d| (d.text.clone(), d.kind))
        } else {
            None
        };
        self.composer = Some(ComposerState {
            file,
            anchor,
            preview,
            edit_of,
        });
        self.composer_edit = TextEdit::default();
        if let Some((d, kind)) = draft {
            self.restore_draft_kind(kind);
            let _ = self.composer_edit.paste(&d);
        }
        self.composer_edit.focused = true;
        self.composer_ui.sel.toolbar = false;
        self.rebuild_annotations();
        self.mount_waiting_composer(tx);
    }

    /// Makes the anchor available to layout. A row that is already mounted needs no scroll
    /// request here. An unseen virtual row must mount before its editor can measure itself.
    pub(super) fn mount_waiting_composer(&mut self, tx: &mut Tx) {
        if self.composer_ui.height.is_some() {
            return;
        }
        let Some(c) = self.composer.as_ref() else { return };
        let Some(local) = self.local(c.file) else { return };
        let end = LineRef::new(c.anchor.side(), c.anchor.end_line());
        if self.active().collapsed(local) {
            self.active_mut().set_collapsed(local, false);
        }
        if !self.active().shows_line(local, end) && self.active_mut().reveal_line(local, end) && self.active().needs_texts(local) {
            self.fetch_texts(local);
        }
        let state = self.active();
        if let Some(row) = state.row_of_line(local, end).and_then(|r| state.row_key(r as usize)) {
            tx.read_layout(row.clone(), move |_: &mut App, rect, tx| {
                tx.live_only();
                if rect.is_none() {
                    tx.scroll_into_view(row);
                }
            });
        }
    }

    /// Reveals the inline editor once it has a measured height, and again only when it grows
    /// while focused. A scroll, a reply elsewhere, or a collapsing editor only changes its
    /// position or reduces its height.
    pub(crate) fn composer_laid_out(&mut self, rect: [f32; 4], tx: &mut Tx) {
        tx.live_only();
        let height = rect[3];
        if self.composer_ui.height.replace(height).is_some_and(|old| height <= old + 0.5) || !self.composer_edit.focused {
            return;
        }
        let Some(c) = &self.composer else { return };
        let (file, anchor) = (c.file, c.anchor);
        let Some(local) = self.local(file) else { return };
        let state = self.active();
        let (start, end) = anchor.lines();
        let row_key = |n| {
            state
                .row_of_line(local, LineRef::new(anchor.side(), n))
                .and_then(|r| state.row_key(r as usize))
        };
        let Some(last) = row_key(end) else { return };
        // Queue the reads together so they describe the same layout. The first selected row
        // may be virtualized away, in which case only its last line can be kept visible.
        let bounds = std::rc::Rc::new(std::cell::Cell::new((None, None)));
        if start != end
            && let Some(first) = row_key(start)
        {
            let bounds = bounds.clone();
            tx.read_layout(first, move |_: &mut App, r, tx| {
                tx.live_only();
                bounds.set((r.map(|r| r[1]), None));
            });
        }
        let code_bounds = bounds.clone();
        tx.read_layout(format!("{last}/line"), move |_: &mut App, r, tx| {
            tx.live_only();
            code_bounds.set((code_bounds.get().0, r));
        });
        tx.read_layout(SCROLL_KEY, move |s: &mut App, viewport, tx| {
            tx.live_only();
            let (Some([_, top, _, room]), (first, Some(last))) = (viewport, bounds.get()) else {
                return;
            };
            if !s.composer_edit.focused || s.composer.as_ref().map(|c| (c.file, c.anchor)) != Some((file, anchor)) {
                return;
            }
            let at = s.active().scroll_offset();
            let bottom = rect[1] + height;
            let start = first.unwrap_or(last[1]);
            let header = s.active().sticky_header_height();
            let clear_top = top + header;
            let last_segment = (last[1] + last[3] - s.active().metrics().line).max(last[1]);
            let keep_end = last_segment - clear_top;
            let down = bottom - (top + room);
            let delta = if bottom - last_segment > room - header {
                // A very tall editor yields to the last code segment and the start of the field.
                keep_end
            } else if down > 0.5 {
                down
            } else if bottom - start <= room - header {
                (start - clear_top).min(0.0)
            } else {
                keep_end.min(0.0)
            };
            if delta.abs() > 0.5 {
                tx.scroll_to_y(SCROLL_KEY, (at + delta).max(0.0));
            }
        });
    }

    pub fn open_edit(&mut self, thread_id: &str, message_id: &str, tx: &mut Tx) {
        let Some(t) = ops::thread(&self.mirror, thread_id) else {
            return;
        };
        let Some(m) = t.messages.iter().find(|m| m.id == message_id) else {
            return;
        };
        if m.author.as_deref().is_some_and(|a| !a.trim().is_empty()) {
            self.status = "Only your own messages can be edited".into();
            return;
        }
        let Some(g) = self.file_of_thread(t) else {
            self.status = "Edit artifact comments from the Conversation".into();
            return;
        };
        let (anchor, body) = (t.anchor, m.body.clone());
        self.reset_composer_ui(ComposerMode::Comment);
        self.open_composer(g, anchor, String::new(), Some((thread_id.to_owned(), message_id.to_owned())), tx);
        let _ = self.composer_edit.paste(&body);
    }

    /// Discards the unsent comment and closes the editor.
    pub fn cancel_composer(&mut self) {
        self.close_composer(false);
    }

    /// Closes the editor and keeps the unsent comment. Empty text removes an earlier draft.
    pub fn keep_composer_draft(&mut self) {
        self.close_composer(true);
    }

    fn close_composer(&mut self, keep_draft: bool) {
        let code = self.composer.take();
        let artifact = self.composer_ui.artifact.take();
        self.composer_ui.expanded = false;
        self.composer_ui.height = None;
        self.close_overlay(Overlay::Composer);
        let text = if keep_draft && !self.composer_edit.text.trim().is_empty() {
            std::mem::take(&mut self.composer_edit.text)
        } else {
            String::new()
        };
        self.composer_edit = TextEdit::default();
        let kind = (!text.is_empty()).then(|| self.composer_kind(&text).0);
        let draft = if let Some(a) = artifact {
            let previous = self.artifact_draft(&a.file_path, &a.target);
            draft_changed(previous, &text, kind).then(|| Draft {
                file_path: a.file_path,
                target: Some(a.target),
                text,
                kind,
                ..Draft::default()
            })
        } else if let Some(c) = code.as_ref().filter(|c| c.edit_of.is_none()) {
            let previous = self.code_draft(c.file, c.anchor);
            draft_changed(previous, &text, kind).then(|| Draft {
                repo: previous.map_or_else(|| self.repo_tag(c.file), |d| &d.repo).to_owned(),
                file_path: self.diff.files()[c.file].path.clone(),
                anchor: c.anchor,
                text,
                kind,
                ..Draft::default()
            })
        } else {
            None
        };
        let changed = draft.is_some_and(|draft| self.mutate(|s| ops::save_draft(s, draft)));
        if !changed && code.is_some() {
            self.rebuild_annotations();
        }
    }

    /// Sends the composer: a thread with its kind, target and snapshot; a Question also queues
    /// an answer and raises an `ask` event.
    pub fn submit_composer(&mut self, body: String) {
        let (kind, blocking) = self.composer_kind(&body);
        let extra = ops::ThreadExtra {
            kind: Some(kind),
            blocking,
            target: None,
        };
        let id = if let Some(a) = self.composer_ui.artifact.take() {
            let snapshot = ops::artifact_snapshot(&self.mirror, &a.target);
            let extra = ops::ThreadExtra {
                target: Some(a.target.clone()),
                ..extra
            };
            self.mutate(|s| {
                ops::save_draft(
                    s,
                    Draft {
                        file_path: a.file_path.clone(),
                        target: Some(a.target),
                        ..Draft::default()
                    },
                );
                ops::add_thread_with(s, "", &a.file_path, Anchor::default(), &body, None, snapshot, extra)
            })
        } else {
            let Some(c) = self.composer.take() else { return };
            if let Some((t, m)) = c.edit_of {
                self.mutate(|s| ops::edit_message(s, &t, &m, &body));
                self.after_send(t, "Message saved");
                return;
            }
            let repo = self.repo_tag(c.file).to_owned();
            let f = &self.diff.files()[c.file];
            let path = f.path.clone();
            let draft_repo = self.code_draft(c.file, c.anchor).map(|d| d.repo.clone());
            let snapshot = ops::snapshot_at(f, &c.anchor, &path).map(|mut s| {
                s.language = rain_diffview::language(&path).map(str::to_owned);
                s
            });
            let id = self.mutate(|s| {
                ops::take_draft(s, draft_repo.as_deref().unwrap_or(&repo), &path, c.anchor);
                let id = ops::add_thread_with(s, &repo, &path, c.anchor, &body, None, snapshot, extra);
                ops::stamp_commit(s, &id);
                id
            });
            if let Some(local) = self.local(c.file) {
                let posted = Annotation::new(c.file, c.anchor, id.clone());
                self.active_mut().set_cursor(Some((local, posted.at())));
                self.composer_ui.posted = Some(posted);
            }
            id
        };
        if kind == ThreadKind::Question {
            self.ask_agent(&id, &body);
        } else {
            self.push_ui_event(EventKind::Thread, &id, json!({"kind": kind.label()}));
        }
        let msg = if kind == ThreadKind::Question {
            "Question sent: waiting for an answer"
        } else {
            "Comment saved"
        };
        self.after_send(id, msg);
    }

    /// Restore thread order and release focus once the cursor leaves the posted line. Return true if the view changed.
    pub(super) fn leave_posted_line(&mut self) -> bool {
        let Some(p) = &self.composer_ui.posted else { return false };
        let cursor = self.active().cursor().map(|(f, at)| (self.global(f), at));
        if cursor == Some((p.file, p.at())) {
            return false;
        }
        let stacked = self
            .diff
            .annotations()
            .iter()
            .any(|a| a.file == p.file && a.at() == p.at() && a.id != p.id);
        let focused = self.focused_thread.as_ref() == Some(&p.id);
        if focused {
            self.focused_thread = None;
        }
        if let Some((file, anchor, _)) = self.comment_selection()
            && (file, anchor) == (p.file, p.anchor)
        {
            self.composer_ui.sel.copy_only = Some((file, anchor));
        }
        self.composer_ui.posted = None;
        if stacked {
            self.rebuild_annotations();
        }
        stacked || focused
    }

    fn after_send(&mut self, id: String, msg: &str) {
        self.focused_thread = Some(id);
        self.composer_edit = TextEdit::default();
        self.composer_ui.expanded = false;
        self.composer_ui.height = None;
        self.close_overlay(Overlay::Composer);
        self.composer_ui.sel.toolbar = false;
        self.rebuild_annotations();
        self.status = msg.into();
    }

    /// The thread keys act on: the focused card, else one anchored on the cursor's line.
    pub fn target_thread(&self) -> Option<String> {
        if let Some(t) = &self.focused_thread
            && ops::thread(&self.mirror, t).is_some()
        {
            return Some(t.clone());
        }
        let (local, at) = self.active().cursor()?;
        let g = self.global(local);
        self.mirror
            .threads
            .iter()
            .find(|t| {
                self.file_of_thread(t) == Some(g) && t.anchor.side() == at.side && {
                    let (a, b) = t.anchor.lines();
                    a <= at.line && at.line <= b
                }
            })
            .map(|t| t.id.clone())
    }

    /// `a x ? d` from the window: `x` asks for a reason, `a` confirms a thread that reads as
    /// addressed.
    pub fn dispose(&mut self, d: Disposition) {
        let Some(id) = self.target_thread() else {
            self.status = "No thread here: focus a comment or put the cursor on its line".into();
            return;
        };
        let Some(t) = ops::thread(&self.mirror, &id) else { return };
        let confirm = d == Disposition::Agree && rain_comments::ui::confirmable(t);
        if !confirm && !rain_comments::ui::takes_dispositions(t) {
            self.status = "Your own thread: reply, resolve or delete it".into();
            return;
        }
        let action = match d {
            _ if confirm => CardAction::Confirm,
            Disposition::Dismiss => CardAction::OpenDismiss,
            d => CardAction::Disposition(d),
        };
        let mut tx = Tx::default();
        self.card_action(&id, action, &mut tx);
    }

    pub fn open_reply(&mut self, tx: &mut Tx) {
        match self.target_thread() {
            Some(id) => {
                self.expanded.insert(id.clone());
                self.start_reply(&id, "");
                self.focused_thread = Some(id.clone());
                self.rebuild_annotations();
                self.goto_thread(&id, tx);
            }
            None => self.status = "No thread here to reply to".into(),
        }
    }

    /// Opens `id`'s reply box with the draft it was left with, else `seed`; Ask's `seed` leads a
    /// draft that doesn't mention Claude. A reply open on another thread keeps its text.
    fn start_reply(&mut self, id: &str, seed: &str) {
        self.keep_reply_draft();
        let text = match self.reply_drafts.remove(id) {
            Some(d) if !seed.is_empty() && !mentions_claude(&d) => format!("{seed}{d}"),
            Some(d) => d,
            None => seed.to_owned(),
        };
        self.reply_to = Some(id.to_owned());
        if !text.is_empty() {
            let _ = self.reply_edit.paste(&text);
        }
        self.reply_edit.focused = true;
    }

    /// Closes the reply box, keeping its text for when that thread's reply opens again.
    pub(crate) fn keep_reply_draft(&mut self) {
        if let Some(id) = self.reply_to.take() {
            let text = std::mem::take(&mut self.reply_edit.text);
            if text.trim().is_empty() || text.trim() == ASK_SEED.trim() {
                self.reply_drafts.remove(&id);
            } else {
                self.reply_drafts.insert(id, text);
                self.status = "Reply kept as a draft: Reply on that thread brings it back".into();
            }
        }
        self.reply_edit = TextEdit::default();
    }

    /// Send on an empty composer: says why nothing went.
    pub fn nothing_to_send(&mut self) {
        let what = if self.composer.as_ref().is_some_and(|c| c.edit_of.is_some()) {
            "the message"
        } else if self.composer_ui.mode == ComposerMode::Question {
            "a question"
        } else {
            "a comment"
        };
        self.status = format!("Nothing to send: type {what} first");
    }

    /// Undo on a deleted thread: puts it back where it was, focused. A question whose answer
    /// the delete cut off is asked again.
    pub fn restore_thread(&mut self, t: Thread, at: usize) {
        let id = t.id.clone();
        let asked = t
            .answer
            .as_ref()
            .is_some_and(|a| a.status.pending())
            .then(|| super::ask::last_question(&t));
        if self.mutate(|s| ops::restore_thread(s, t, at)) {
            self.push_ui_event(EventKind::State, &id, json!({"state": "restored"}));
            if let Some(q) = asked {
                self.ask_agent(&id, &q);
            }
            self.focused_thread = Some(id);
            self.rebuild_annotations();
            self.status = "Thread restored".into();
        }
    }

    /// `u`: undoes the latest of a delete whose Undo still shows and the last accept.
    pub fn undo_latest(&mut self, tx: &mut Tx) {
        let delete = self
            .conversation
            .toasts
            .iter()
            .filter_map(|t| match &t.action {
                Some(ToastAction::Restore(_, _, when)) => Some((when.clone(), t.key.clone())),
                _ => None,
            })
            .max();
        let accept = self.mirror.accepted.iter().rev().find(|a| !a.undone).map(|a| a.at.clone());
        match delete {
            Some((when, key)) if accept.is_none_or(|a| a <= when) => self.toast_action(&key, tx),
            _ => self.undo_accept(tx),
        }
    }

    pub fn card_action(&mut self, id: &str, action: CardAction, tx: &mut Tx) {
        if let CardAction::Hover(inside) = action {
            if inside {
                self.composer_ui.hovered = Some(id.to_owned());
            } else if self.composer_ui.hovered.as_deref() == Some(id) {
                self.composer_ui.hovered = None;
            }
            return;
        }
        self.focused_thread = Some(id.to_owned());
        if !matches!(action, CardAction::OpenDismiss | CardAction::Dismiss(_)) {
            self.composer_ui.dismissing = None;
        }
        match action {
            CardAction::Hover(_) => {}
            CardAction::Toggle if ops::thread(&self.mirror, id).is_some_and(|t| self.folds_to_gutter(t)) => {
                self.toggle_fold(id);
            }
            CardAction::Toggle => {
                if !self.expanded.remove(id) {
                    self.expanded.insert(id.to_owned());
                }
                self.drop_hidden_reply();
            }
            CardAction::AskReply => {
                self.folded.remove(id);
                self.expanded.insert(id.to_owned());
                self.start_reply(id, ASK_SEED);
            }
            CardAction::OpenReply => {
                self.folded.remove(id);
                self.expanded.insert(id.to_owned());
                self.start_reply(id, "");
            }
            CardAction::CancelReply => self.keep_reply_draft(),
            CardAction::EmptyReply => self.status = "Nothing to send: type a reply first".into(),
            CardAction::Reply(body) => {
                let saved = self.mutate(|s| ops::reply(s, id, &body, None)).is_some();
                self.reply_to = None;
                self.reply_edit = TextEdit::default();
                if !saved {
                    self.reply_drafts.insert(id.to_owned(), body);
                    self.status = "Reply not sent: the thread is gone".into();
                } else {
                    self.reply_drafts.remove(id);
                    self.status = "Reply saved".into();
                    let question = ops::thread(&self.mirror, id).is_some_and(|t| t.kind() == ThreadKind::Question);
                    if question || mentions_claude(&body) {
                        self.ask_agent(id, &body);
                    } else {
                        self.push_ui_event(EventKind::Reply, id, json!({}));
                    }
                }
            }
            CardAction::Disposition(Disposition::Dismiss) => {
                let on = ops::thread(&self.mirror, id).is_some_and(|t| t.disposition == Some(Disposition::Dismiss));
                if on {
                    self.mutate(|s| {
                        ops::set_disposition(s, id, None);
                        ops::reopen(s, id);
                    });
                    self.status = "Dismissal undone".into();
                } else {
                    self.composer_ui.dismissing = Some(id.to_owned());
                }
            }
            CardAction::Disposition(d) => {
                self.mutate(|s| ops::toggle_disposition(s, id, d));
                let now = ops::thread(&self.mirror, id).and_then(|t| t.disposition);
                self.status = match now {
                    Some(d) => format!("Thread marked {}", d.label()),
                    None => "Disposition cleared".into(),
                };
                self.push_ui_event(EventKind::Disposition, id, json!({"disposition": now}));
                if now == Some(Disposition::Ask) {
                    self.expanded.insert(id.to_owned());
                    self.start_reply(id, ASK_SEED);
                }
            }
            CardAction::OpenDismiss => {
                let on = ops::thread(&self.mirror, id).is_some_and(|t| t.disposition == Some(Disposition::Dismiss));
                if on {
                    return self.card_action(id, CardAction::Disposition(Disposition::Dismiss), tx);
                }
                self.composer_ui.dismissing = Some(id.to_owned());
                self.status = "Dismiss because: pick a reason".into();
            }
            CardAction::Dismiss(reason) => {
                self.mutate(|s| {
                    ops::set_disposition(s, id, Some(Disposition::Dismiss));
                    ops::dismiss(s, id, reason);
                });
                self.composer_ui.dismissing = None;
                self.push_ui_event(EventKind::State, id, json!({"state": "dismissed", "reason": reason}));
                self.status = format!("Dismissed: {}", reason.label());
            }
            CardAction::Confirm => {
                self.mutate(|s| ops::confirm_addressed(s, id));
                self.push_ui_event(EventKind::State, id, json!({"state": "addressed", "confirmed": true}));
                self.status = "Confirmed addressed".into();
            }
            CardAction::Reopen => {
                self.mutate(|s| {
                    ops::reopen(s, id);
                    ops::set_disposition(s, id, None);
                });
                self.push_ui_event(EventKind::State, id, json!({"state": "open"}));
                self.status = "Thread reopened".into();
            }
            CardAction::Resolve => {
                self.mutate(|s| ops::resolve(s, id));
                self.push_ui_event(EventKind::State, id, json!({"state": "resolved"}));
                self.status = "Thread resolved".into();
            }
            CardAction::CloseOrphan => {
                self.mutate(|s| ops::resolve(s, id));
                self.push_ui_event(EventKind::State, id, json!({"state": "resolved", "orphan": true}));
                self.status = "Orphan closed; its last-seen code stays with the thread".into();
            }
            CardAction::Attach => self.attach_orphan(id),
            CardAction::Retry => {
                let q = ops::thread(&self.mirror, id).map(super::ask::last_question).unwrap_or_default();
                self.ask_agent(id, &q);
            }
            CardAction::CancelAnswer => self.cancel_answer(id),
            CardAction::EditMessage(m) => self.open_edit(id, &m, tx),
            CardAction::Delete => {
                let mine = ops::thread(&self.mirror, id)
                    .is_some_and(|t| t.messages.iter().all(|m| m.author.as_deref().is_none_or(|a| a.trim().is_empty())));
                if mine {
                    let gone = self.mutate(|s| {
                        let at = s.threads.iter().position(|t| t.id == id)?;
                        let t = s.threads[at].clone();
                        ops::delete_thread(s, id);
                        Some((t, at))
                    });
                    self.focused_thread = None;
                    self.status = "Thread deleted".into();
                    if let Some((t, at)) = gone {
                        self.push_ui_event(EventKind::State, id, json!({"state": "deleted"}));
                        self.push_toast(
                            format!("deleted-{id}"),
                            "Thread deleted".into(),
                            Some(ToastAction::Restore(Box::new(t), at, rain_comments::clock::now_iso())),
                        );
                        tx.wake_after(UNDO_DELETE_FOR + std::time::Duration::from_millis(20));
                    }
                } else {
                    self.status = "Threads with the agent's messages are resolved or dismissed, not deleted".into();
                }
            }
        }
        self.rebuild_annotations();
    }

    pub fn copy_all(&mut self, tx: &mut Tx) {
        let text = rain_comments::comments_output(&self.mirror, None);
        let n = self.mirror.threads.len();
        tx.copy(text);
        self.status = format!("Copied {n} thread(s) for Claude");
    }
}

fn draft_changed(previous: Option<&Draft>, text: &str, kind: Option<ThreadKind>) -> bool {
    previous.map_or_else(|| !text.is_empty(), |d| text.is_empty() || d.text != text || d.kind != kind)
}

/// A line thread still on its own line: neither outdated nor orphaned, nor about the whole file.
fn on_its_line(t: &Thread) -> bool {
    matches!(t.placement(), AnchorState::Placed | AnchorState::Moved) && t.target_kind() == TargetKind::Line
}

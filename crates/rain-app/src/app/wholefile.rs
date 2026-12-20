//! Whole-file diffs: every unchanged line of a file, or of every file, opened around its changes.

mod reader;

use reader::{BATCH, Budget, Completion, Job, Readers, Reservation};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rain_core::{FileDiff, FileStatus};
use rain_diffview::PreparedTexts;

use rune::Tx;

use super::App;
use crate::load::LARGE_FILE_LINES;

/// Why a file can't be opened whole, as the status line says it.
fn not_wholeable(f: &FileDiff) -> Option<&'static str> {
    match f.status {
        FileStatus::Added | FileStatus::Deleted => Some("Already the whole file"),
        _ if f.binary => Some("A binary file has no lines to open"),
        _ if f.hunks.is_empty() => Some("No changed lines to open around"),
        _ => None,
    }
}

const FRAME_BYTES: usize = 2 * 1024 * 1024;

struct Series {
    total: usize,
    pending: BTreeSet<usize>,
    skipped: String,
    failed: usize,
    limited: usize,
}

#[derive(Default)]
pub(crate) struct WholeFiles {
    budget: Arc<Budget>,
    installed: HashMap<usize, Reservation>,
    waiting: VecDeque<usize>,
    tickets: HashMap<usize, Arc<AtomicBool>>,
    readers: Option<Readers>,
    incoming: usize,
    ready: VecDeque<Completion>,
    series: Option<Series>,
}

impl WholeFiles {
    pub(super) fn clear(&mut self) {
        for (_, stop) in self.tickets.drain() {
            stop.store(true, Ordering::Relaxed);
        }
        self.ready.clear();
        self.waiting.clear();
        self.installed.clear();
        self.series = None;
    }

    fn cancel(&mut self, g: usize) {
        if let Some(stop) = self.tickets.remove(&g) {
            if let Some(series) = &mut self.series
                && series.pending.remove(&g)
            {
                series.total -= 1;
            }
            self.ready.retain(|r| r.file != g);
            stop.store(true, Ordering::Relaxed);
            self.waiting.retain(|&f| f != g);
        }
        self.installed.remove(&g);
    }

    fn enqueue(&mut self, g: usize, priority: bool) {
        if self.tickets.contains_key(&g) {
            return;
        }
        self.tickets.insert(g, Arc::default());
        if priority {
            self.waiting.push_front(g);
        } else {
            self.waiting.push_back(g);
        }
    }

    fn next_frame(&mut self) -> Vec<Completion> {
        let mut bytes = 0;
        let mut count = 0;
        for item in self.ready.iter().take(BATCH) {
            let cost = item.result.as_ref().map_or(0, |t| t.charge.bytes);
            if count > 0 && bytes + cost > FRAME_BYTES {
                break;
            }
            bytes += cost;
            count += 1;
        }
        self.ready.drain(..count).collect()
    }
}

impl Drop for WholeFiles {
    fn drop(&mut self) {
        self.clear();
    }
}

impl App {
    /// `z`: shows the current file whole, or folds it back.
    pub fn toggle_whole_file(&mut self, tx: &mut Tx) {
        if let Some(g) = self.current() {
            self.toggle_whole(g, tx);
        }
    }

    /// The way back from `E`: every file of every diff folds to its changes, opened context too,
    /// releasing the texts and their line indexes.
    pub fn collapse_all_context(&mut self, tx: &mut Tx) {
        let a = self.active();
        let n = (0..a.files().len())
            .filter(|&l| a.whole(l) || a.opened(l).is_some_and(|o| o.revealed.iter().any(|&r| r != (0, 0))))
            .count();
        if n == 0 && self.whole.installed.is_empty() && self.whole.tickets.is_empty() {
            self.status = "Already only the changes".into();
            return;
        }
        // Removing the texts also folds their rows. Clear the intent afterwards to avoid a second layout.
        let dropped = self.whole.installed.keys().map(|&g| (g, PreparedTexts::default())).collect();
        self.set_texts_everywhere(dropped);
        self.diff.set_whole_where(false, |_| true);
        for v in self.subsets_mut() {
            v.diff.set_whole_where(false, |_| true);
        }
        self.whole.clear();
        if let Some(l) = self.active().cursor().map(|(f, _)| f) {
            self.keep_cursor(l, tx);
        }
        self.status = format!("Changes only: {n} file{} folded", if n == 1 { "" } else { "s" });
    }

    /// Whether full-list file `g` shows whole in the diff on screen, or will once its texts arrive.
    pub fn is_whole(&self, g: usize) -> bool {
        self.local(g).is_some_and(|l| self.active().whole(l))
    }

    /// Shows full-list file `g` whole, or folds it back and drops its texts.
    pub fn toggle_whole(&mut self, g: usize, tx: &mut Tx) {
        let Some(local) = self.local(g) else { return };
        let Some(f) = self.diff.files().get(g).cloned() else { return };
        if self.is_whole(g) {
            if self.diff.expandable(g) {
                self.set_texts_everywhere(vec![(g, PreparedTexts::default())]);
            }
            self.set_whole_everywhere(g, false);
            self.whole.cancel(g);
            self.status = format!("{}: changes only", f.path);
            self.keep_cursor(local, tx);
            return;
        }
        if let Some(why) = not_wholeable(&f) {
            self.status = why.into();
            return;
        }
        if !self.has_repo(g) {
            self.status = "Whole file needs a git repo (fixture)".into();
            return;
        }
        if self.active().collapsed(local) {
            self.active_mut().set_collapsed(local, false);
        }
        self.set_whole_everywhere(g, true);
        if self.active().expandable(local) {
            self.status = format!("{}: whole file", f.path);
            self.keep_cursor(local, tx);
        } else {
            self.fetch_texts(local);
        }
        if f.lines.len() > LARGE_FILE_LINES && self.whole.tickets.contains_key(&g) {
            self.status = format!("{} lines: opening takes about a second", group(f.lines.len()));
        }
    }

    /// `E` opens the active diff in groups, skipping patches over [`LARGE_FILE_LINES`].
    pub fn expand_all_context(&mut self, _tx: &mut Tx) {
        let a = self.active();
        let mut picked: Vec<usize> = Vec::new();
        let mut huge = 0;
        for (local, f) in a.files().iter().enumerate() {
            if not_wholeable(f).is_some() || a.whole(local) {
                continue;
            }
            if f.lines.len() > LARGE_FILE_LINES {
                huge += 1;
                continue;
            }
            picked.push(self.global(local));
        }
        let skipped = if huge > 0 {
            format!(", {huge} over {} lines skipped", group(LARGE_FILE_LINES))
        } else {
            String::new()
        };
        if picked.is_empty() {
            self.status = format!("No file left to open whole{skipped}");
            return;
        }
        picked.retain(|&g| self.has_repo(g));
        if picked.is_empty() {
            self.status = "Whole file needs a git repo (fixture)".into();
            return;
        }
        let keys: BTreeSet<(u16, String)> = picked
            .iter()
            .map(|&g| (self.diff.files()[g].repo, self.diff.files()[g].path.clone()))
            .collect();
        let pick = |f: &FileDiff| keys.contains(&(f.repo, f.path.clone()));
        self.diff.set_whole_where(true, pick);
        for v in self.subsets_mut() {
            v.diff.set_whole_where(true, pick);
        }
        let total = picked.len();
        let pending: BTreeSet<_> = picked.into_iter().filter(|&g| self.diff.needs_texts(g)).collect();
        for &g in &pending {
            self.whole.enqueue(g, false);
        }
        self.whole.series = Some(Series {
            total,
            pending,
            skipped,
            failed: 0,
            limited: 0,
        });
        self.status = format!("Whole file 0/{total}");
        self.dispatch_texts();
    }

    /// Request whole-file text for file `local` in the active view. Repeated requests share the same read.
    pub fn fetch_texts(&mut self, local: usize) {
        let g = self.global(local);
        if !self.has_repo(g) {
            self.status = "No repository to read the whole file from".into();
            return;
        }
        if self.diff.expandable(g) {
            return;
        }
        self.status = format!("Reading {}", self.diff.files()[g].path);
        self.whole.enqueue(g, true);
        self.dispatch_texts();
    }

    fn dispatch_texts(&mut self) {
        // Cancelled jobs still occupy worker slots, but don't delay a fresh group if there's room.
        if self.whole.tickets.len() != self.whole.waiting.len() {
            return;
        }
        if self.whole.waiting.is_empty() {
            self.finish_series();
            return;
        }
        if let Some(wake) = self.wake.clone() {
            if self.whole.readers.is_none() {
                match Readers::start(wake) {
                    Ok(pool) => self.whole.readers = Some(pool),
                    Err(e) => {
                        while let Some(g) = self.whole.waiting.pop_front() {
                            self.whole.tickets.remove(&g);
                            self.set_whole_everywhere(g, false);
                        }
                        self.whole.series = None;
                        self.status = format!("Could not start file readers: {e}");
                        return;
                    }
                }
            }
            while self.whole.incoming < BATCH {
                let Some(g) = self.whole.waiting.pop_front() else { break };
                let job = self.job(g);
                let readers = self.whole.readers.as_ref().unwrap();
                if readers.jobs.try_send(job).is_ok() {
                    self.whole.incoming += 1;
                } else {
                    self.whole.cancel(g);
                    self.set_whole_everywhere(g, false);
                    self.status = "File reader unavailable".into();
                }
            }
        } else {
            let mut done = Vec::new();
            while let Some(g) = self.whole.waiting.pop_front() {
                done.push(self.job(g).run());
            }
            self.apply_texts(done);
            self.finish_series();
        }
    }

    fn finish_series(&mut self) {
        if let Some(series) = self.whole.series.take() {
            let n = series.total.saturating_sub(series.failed);
            let mut skipped = series.skipped;
            if series.limited != 0 {
                skipped.push_str(&format!(", {} skipped (memory limit)", series.limited));
            }
            if series.failed > series.limited {
                skipped.push_str(&format!(", {} unreadable", series.failed - series.limited));
            }
            self.status = format!("Whole file: {n} file{} open{skipped}", if n == 1 { "" } else { "s" });
        }
    }

    pub(super) fn poll_texts(&mut self, tx: &mut Tx) -> bool {
        if self.whole.incoming == 0 && self.whole.tickets.is_empty() && self.whole.series.is_none() {
            return false;
        }
        let Some(readers) = &self.whole.readers else { return false };
        for result in readers.results.try_iter().take(BATCH) {
            self.whole.incoming -= 1;
            if !result.cancel.load(Ordering::Relaxed) {
                self.whole.ready.push_back(result);
            }
        }
        if self.whole.tickets.len() != self.whole.waiting.len() + self.whole.ready.len() {
            return false;
        }
        if self.whole.ready.is_empty() {
            self.dispatch_texts();
            return false;
        }
        self.whole.ready.make_contiguous().sort_unstable_by_key(|item| item.file);
        let frame = self.whole.next_frame();
        let changed = self.apply_texts(frame);
        if changed && self.composer.as_ref().is_some_and(|c| self.diff.expandable(c.file)) {
            self.mount_waiting_composer(tx);
        }
        if self.whole.ready.is_empty() {
            self.dispatch_texts();
        } else if let Some(wake) = &self.wake {
            wake();
        }
        changed
    }

    fn apply_texts(&mut self, results: Vec<Completion>) -> bool {
        let mut texts = Vec::new();
        let mut changed = false;
        for result in results {
            let g = result.file;
            if !self
                .whole
                .tickets
                .get(&g)
                .is_some_and(|current| Arc::ptr_eq(current, &result.cancel))
            {
                continue;
            }
            self.whole.tickets.remove(&g);
            let series = self.whole.series.as_mut().is_some_and(|s| s.pending.remove(&g));
            let wanted = self.diff.needs_texts(g)
                || self
                    .subsets_mut()
                    .any(|v| v.files.iter().position(|&x| x == g).is_some_and(|l| v.diff.needs_texts(l)));
            if !wanted {
                continue;
            }
            changed = true;
            match result.result {
                Ok(t) => {
                    self.whole.installed.insert(g, t.charge);
                    texts.push((g, t.prepared));
                    self.status.clear();
                }
                Err(e) => {
                    let limited = matches!(&e, rain_git::GitError::Io(err) if err.kind() == std::io::ErrorKind::FileTooLarge);
                    self.set_whole_everywhere(g, false);
                    self.status = if limited {
                        format!("{}: whole-file memory limit reached", self.keys[g])
                    } else {
                        format!("Could not read {}: {e}", self.keys[g])
                    };
                    if series && let Some(series) = &mut self.whole.series {
                        series.failed += 1;
                        series.limited += usize::from(limited);
                    }
                }
            }
        }
        self.set_texts_everywhere(texts);
        if let Some(series) = &self.whole.series {
            let remaining = series.pending.len();
            if remaining > 0 {
                self.status = format!("Whole file {}/{}", series.total.saturating_sub(remaining), series.total);
            }
        }
        changed
    }

    pub(crate) fn whole_blocker(&self, g: usize) -> Option<&'static str> {
        self.diff.files().get(g).and_then(|f| not_wholeable(f))
    }

    /// Whether full-list file `g`'s repo is a git folder its whole texts can be read from.
    pub(crate) fn has_repo(&self, g: usize) -> bool {
        self.diff.files().get(g).is_some_and(|f| {
            let r = f.repo as usize;
            matches!(self.resolved.get(r), Some(Some(_))) && self.repos.get(r).is_some_and(|r| !r.dir.as_os_str().is_empty())
        })
    }

    #[cfg(test)]
    pub(crate) fn defer_read(&mut self, file: usize, fail: bool) -> impl FnOnce(&mut App) + use<> {
        self.whole.enqueue(file, true);
        assert_eq!(self.whole.waiting.pop_front(), Some(file));
        let mut job = self.job(file);
        if fail {
            job.dir.push("absent");
        }
        let completed = job.run();
        assert_eq!(completed.result.is_err(), fail);
        move |app| {
            app.apply_texts(vec![completed]);
        }
    }

    #[cfg(test)]
    pub(crate) fn text_usage(&self) -> usize {
        self.whole.budget.used.load(Ordering::Relaxed)
    }

    #[cfg(test)]
    pub(crate) fn limit_texts(&mut self, bytes: usize) {
        Arc::get_mut(&mut self.whole.budget).unwrap().limit = bytes;
    }

    fn job(&self, g: usize) -> Job {
        let diff = self.diff.files()[g].clone();
        let r = diff.repo as usize;
        Job {
            file: g,
            cancel: self.whole.tickets[&g].clone(),
            diff,
            dir: self.repos[r].dir.clone(),
            resolved: self.resolved[r].clone().expect("checked by has_repo"),
            budget: self.whole.budget.clone(),
        }
    }

    /// Marks full-list file `g` whole (or not) in the full diff and every subset holding it, so
    /// a chapter or filter shows it the same way when its texts arrive.
    pub(crate) fn set_whole_everywhere(&mut self, g: usize, on: bool) {
        self.diff.set_whole(g, on);
        for v in self.subsets_mut() {
            if let Some(l) = v.files.iter().position(|&x| x == g) {
                v.diff.set_whole(l, on);
            }
        }
    }

    /// Install prepared text in the main diff and share its indexes with every subset that displays the file.
    fn set_texts_everywhere(&mut self, texts: Vec<(usize, PreparedTexts)>) {
        if texts.is_empty() {
            return;
        }
        if self.subset().is_none() {
            self.diff.set_prepared_texts_many(texts);
            return;
        }
        let files: std::collections::HashSet<usize> = texts.iter().map(|t| t.0).collect();
        self.diff.set_prepared_texts_many(texts);
        for v in self.board.single.iter_mut().chain(self.filter.subset.iter_mut()) {
            let here = v
                .files
                .iter()
                .enumerate()
                .filter_map(|(l, &g)| files.contains(&g).then_some((l, g)));
            v.diff.share_texts_from(&self.diff, here);
        }
    }

    /// After file `local` grew or shrank, brings the cursor's line back into view if it is there.
    fn keep_cursor(&mut self, local: usize, tx: &mut Tx) {
        if let Some((f, at)) = self.active().cursor()
            && f == local
        {
            self.active_mut().scroll_to_line(f, at, tx);
        }
    }
}

/// `500000` → `500,000`.
fn group(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

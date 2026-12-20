//! The Brief behind the Overview tab: the facts from triage, cites that jump into the diff, the
//! check against the loaded diff, and comments or questions on its sections, on Map nodes and on
//! notes (artifact threads).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rain_comments::ComposerMode;
use rain_comments::ops::{self, ThreadExtra};
use rain_core::brief::BriefDoc;
use rain_core::command::Command;
use rain_core::comments::{BRIEF_PATH, MAP_PATH, note_path};
use rain_core::{Anchor, Event, EventKind, FileTag, Side, Target, TargetKind, Thread, ThreadKind, ThreadState};
use rain_diffview::LineRef;
use rain_overview::brief::{BriefCheck, CheckInput, Step};
use rain_triage::{Facts, GroupCount, Triage};
use rune::{TextEdit, Tx};

use super::App;
use super::layout::Overlay;
use super::overview::{PeekState, ReaderTab};

/// What the Overview's Ask button asks the attached agent for.
const BRIEF_REQUEST: &str = "Write a brief for this review and set it with `rain brief set` (docs/agent.md §4).";
/// How long an attached agent has to set a brief before a `brief-missing` event nudges it.
pub const BRIEF_NUDGE_AFTER: Duration = Duration::from_secs(120);
pub const NO_AGENT_FOR_BRIEF: &str =
    "No agent is attached, so nobody can write the brief. Open the review from Claude Code with the rain skill, then ask again.";

/// An open composer on an artifact: what it targets and the title it shows (`Brief › How 2`).
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactDraft {
    pub target: Target,
    pub title: String,
    pub mode: ComposerMode,
}

/// How much of the review narrative is shown in the Overview.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverviewDepth {
    #[default]
    Brief,
    Detailed,
}

impl OverviewDepth {
    /// The two opening sections, with useful existing text for older briefs.
    pub fn opening_sections(doc: &BriefDoc) -> [Option<&str>; 2] {
        let outcome = doc
            .plain_language
            .as_ref()
            .filter(|s| !s.text.trim().is_empty())
            .or(doc.intent.as_ref());
        let logic = doc
            .core_logic
            .as_ref()
            .filter(|s| !s.text.trim().is_empty())
            .map(|s| s.id.as_str())
            .or_else(|| doc.how.first().map(|h| h.id.as_str()));
        let outcome = outcome.map(|s| s.id.as_str());
        if outcome.is_none() && logic.is_none() {
            return [doc.sections().into_iter().next().map(|s| s.id), None];
        }
        [outcome, logic]
    }

    /// Whether an existing section belongs to this reading depth.
    pub fn shows(self, doc: &BriefDoc, id: &str) -> bool {
        self == Self::Detailed || Self::opening_sections(doc).contains(&Some(id))
    }
}

#[derive(Default)]
pub struct BriefState {
    /// The section `c` and `?` act on, while the reader's cursor and selection stay where they
    /// were when it was focused.
    pub focus: Option<String>,
    focus_at: Option<ReaderSpot>,
    pub show_not_covered: bool,
    pub depth: OverviewDepth,
    /// Vertical offset in points to restore after expanding a diagram.
    pub map_return_scroll: Option<f32>,
    pub composer: Option<ArtifactDraft>,
    pub edit: TextEdit,
    pub facts: Facts,
    pub groups: Vec<GroupCount>,
    /// Files a brief need not cite: moves, formatting-only, generated, lockfiles, huge, binary.
    pub noise: BTreeSet<String>,
    /// `None` until the first load picks one.
    pub tab: Option<ReaderTab>,
    pub peek: PeekState,
    /// `(section id, selected text)` of the last text selection in an Overview section body.
    pub selection: Option<(String, String)>,
    /// The section a right-click opened its menu on, and where, in window points.
    pub menu: Option<(String, (f32, f32))>,
    /// The section under the pointer, which shows its Comment / Ask.
    pub hover_section: Option<String>,
    /// The next pending jump puts the reader back after a reload: it keeps the tab.
    pub(crate) restore_tab: bool,
    /// The attached agent was asked for a brief that has not arrived yet.
    pub asked: bool,
    /// When the `brief-missing` nudge's clock started: an agent first seen attached, or the
    /// last ask for a brief, which the nudge never follows sooner than its full wait.
    nudge_from: Option<Instant>,
    /// The nudge went out, or a brief arrived: it never goes out (again).
    nudged: bool,
    /// Lines each file shows, from the last load.
    shown: Arc<Shown>,
    /// [`App::brief_check`] at one Brief revision. A new diff also clears the cache.
    check: RefCell<Option<(u64, Rc<BriefCheck>)>>,
}

/// The reader's cursor, line selection and text selection, to tell whether the user moved on.
type ReaderSpot = (
    Option<(usize, LineRef)>,
    Option<rain_diffview::LineRange>,
    Option<rain_diffview::SpanSelection>,
);

/// Lines a file shows per side, sorted, for the cite check.
type Shown = Vec<(String, Vec<u32>, Vec<u32>)>;

fn shows(shown: &Shown, key: &str, side: Side, (a, b): (u32, u32)) -> bool {
    shown.iter().find(|(k, ..)| k == key).is_some_and(|(_, old, new)| {
        let v = if side == Side::Old { old } else { new };
        let i = v.partition_point(|&n| n < a);
        v.get(i).is_some_and(|&n| n <= b.max(a))
    })
}

impl App {
    /// Keep a section draft when switching depth, but release input focus if the section disappears.
    pub fn set_overview_depth(&mut self, depth: OverviewDepth) {
        if self.brief.depth == depth {
            return;
        }
        self.brief.depth = depth;
        self.close_peek();
        self.brief.hover_section = None;
        self.brief.selection = None;
        self.brief.menu = None;
        if depth == OverviewDepth::Brief
            && let Some(doc) = self.mirror.brief.as_ref()
        {
            let hidden =
                |target: &Target| target.kind == TargetKind::Brief && target.section.as_deref().is_some_and(|id| !depth.shows(doc, id));
            if self.brief.composer.as_ref().is_some_and(|draft| hidden(&draft.target)) {
                self.brief.edit.focused = false;
            }
            if self
                .reply_to
                .as_ref()
                .and_then(|id| ops::thread(&self.mirror, id))
                .and_then(|t| t.target.as_ref())
                .is_some_and(hidden)
            {
                self.keep_reply_draft();
            }
        }
    }

    pub fn brief_doc(&self) -> Option<&BriefDoc> {
        self.mirror.brief.as_ref()
    }

    /// The no-brief card's button: an `ask` event with `request: "brief"` and no thread, which
    /// only the attached agent takes (the launcher answers threads, and can't set a brief).
    pub fn ask_for_brief(&mut self) {
        if !self.agent_attached() {
            self.brief.asked = false;
            self.status = NO_AGENT_FOR_BRIEF.into();
            return;
        }
        self.shared.push_event(Event {
            at: rain_comments::clock::now_iso(),
            kind: EventKind::Ask,
            data: serde_json::json!({ "request": "brief", "question": BRIEF_REQUEST }),
            ..Event::default()
        });
        self.shared.notify_waiters();
        self.brief.asked = true;
        self.brief.nudge_from = Some(Instant::now());
        self.status = "Asked the agent for a brief".into();
    }

    pub(crate) fn brief_nudge_poll(&mut self, tx: &mut Tx) {
        if let Some(d) = self.brief_nudge_at(Instant::now()) {
            tx.wake_after(d);
        }
    }

    /// One `brief-missing` event, [`BRIEF_NUDGE_AFTER`] after an agent first attaches with no
    /// brief set, or after the last ask for one went that long unanswered; never once a brief
    /// arrives. Returns how long until it is due.
    pub(crate) fn brief_nudge_at(&mut self, now: Instant) -> Option<Duration> {
        if self.brief.nudged || self.brief_doc().is_some() {
            self.brief.nudged = true;
            return None;
        }
        if self.brief.nudge_from.is_none() && self.agent_attached() {
            self.brief.nudge_from = Some(now);
        }
        let due = self.brief.nudge_from? + BRIEF_NUDGE_AFTER;
        if now < due {
            return Some(due - now);
        }
        self.shared.push_event(Event {
            at: rain_comments::clock::now_iso(),
            kind: EventKind::BriefMissing,
            data: serde_json::json!({ "request": "brief", "question": BRIEF_REQUEST }),
            ..Event::default()
        });
        self.shared.notify_waiters();
        self.brief.nudged = true;
        None
    }

    /// Prepare the line index before locking, then bind the check to the targets actually published.
    pub(crate) fn prepare_brief_check(
        &mut self,
        t: &Triage,
    ) -> impl FnOnce(&[rain_core::SessionRepo]) -> rain_core::session::BriefCheck + use<> {
        self.brief.facts = t.facts.clone();
        self.brief.groups = t.groups.clone();
        self.brief.noise = t
            .items
            .iter()
            .filter(|i| !i.group.is_change() && i.group != rain_triage::Group::Tests)
            .map(|i| i.key.clone())
            .collect();
        let shown: Arc<Shown> = Arc::new(self.shown_lines());
        self.brief.shown = shown.clone();
        self.brief.check.replace(None);
        let keys = self.keys.clone();
        let noise = self.brief.noise.clone();
        move |repos: &[rain_core::SessionRepo]| -> rain_core::session::BriefCheck {
            let targets = Self::brief_targets(repos);
            Box::new(move |doc| {
                let shown_fn = |k: &str, side: Side, l: (u32, u32)| shows(&shown, k, side, l);
                let c = rain_overview::brief::check(
                    doc,
                    &CheckInput {
                        keys: &keys,
                        noise: &noise,
                        targets: &targets,
                        shown: Some(&shown_fn),
                    },
                );
                serde_json::to_value(c).unwrap_or_default()
            })
        }
    }

    fn shown_lines(&self) -> Shown {
        self.diff
            .files()
            .iter()
            .zip(&self.keys)
            .map(|(f, k)| {
                let mut old: Vec<u32> = f.lines.iter().map(|l| l.old).filter(|&n| n > 0).collect();
                let mut new: Vec<u32> = f.lines.iter().map(|l| l.new).filter(|&n| n > 0).collect();
                // A parsed diff's numbers already ascend per side; sort only what doesn't.
                for v in [&mut old, &mut new] {
                    if !v.is_sorted() {
                        v.sort_unstable();
                    }
                }
                (k.clone(), old, new)
            })
            .collect()
    }

    /// Pair each repository ID with the commit loaded for its review.
    fn brief_targets(repos: &[rain_core::SessionRepo]) -> Vec<(String, String)> {
        repos.iter().map(|r| (r.id.clone(), r.target.clone())).collect()
    }

    /// Validate the Brief once per revision and loaded diff. Unrelated comments reuse the result.
    pub fn brief_check(&self) -> Option<Rc<BriefCheck>> {
        let doc = self.brief_doc()?;
        if let Some((v, c)) = &*self.brief.check.borrow()
            && *v == self.mirror.brief_version
        {
            return Some(Rc::clone(c));
        }
        let shown = &self.brief.shown;
        let shown_fn = |k: &str, side: Side, l: (u32, u32)| shows(shown, k, side, l);
        let targets = Self::brief_targets(&self.mirror.repos);
        let check = Rc::new(rain_overview::brief::check(
            doc,
            &CheckInput {
                keys: &self.keys,
                noise: &self.brief.noise,
                targets: &targets,
                shown: Some(&shown_fn),
            },
        ));
        self.brief.check.replace(Some((self.mirror.brief_version, Rc::clone(&check))));
        Some(check)
    }

    pub(crate) fn tour_step_count(&self) -> usize {
        self.brief_doc().map_or(0, BriefDoc::tour_step_count)
    }

    /// All steps with their cites resolved against the loaded diff.
    pub fn tour_steps(&self) -> Vec<Step> {
        self.brief_doc()
            .map(|d| rain_overview::brief::tour(d, &self.keys))
            .unwrap_or_default()
    }

    /// Files the brief's `notCovered` globs leave out of its narrative.
    pub fn not_covered_files(&self) -> Vec<String> {
        let Some(n) = self.brief_doc().and_then(|d| d.not_covered.as_ref()) else {
            return Vec::new();
        };
        let set = rain_overview::glob_set(n.paths.iter().map(String::as_str));
        self.keys.iter().filter(|k| set.is_match(k.as_str())).cloned().collect()
    }

    /// Jumps to a cite or a code span: its file, at its first line when it has one.
    pub fn goto_cite(&mut self, path: &str, lines: Option<(u32, u32)>, side: Side, tx: &mut Tx) {
        let Some(g) = rain_overview::brief::resolve(path, &self.keys).and_then(|k| self.index_of(k)) else {
            self.status = format!("{path} is not in this diff");
            return;
        };
        match lines {
            Some((a, _)) => self.goto_line(g, LineRef::new(side, a), tx),
            None => self.goto_file(g, tx),
        }
        if self.status.is_empty() || !self.status.starts_with("Line ") {
            self.status = format!("From the brief: {}", self.keys[g]);
        }
    }

    fn reader_spot(&self) -> ReaderSpot {
        let a = self.active();
        (a.cursor(), a.selection(), a.span_selection().cloned())
    }

    pub fn focus_section(&mut self, id: &str) {
        self.brief.focus = Some(id.to_owned());
        self.brief.focus_at = Some(self.reader_spot());
        if let Some(d) = self.brief_doc() {
            let title = rain_overview::brief::section_title(d, id);
            self.status = crate::keys::with_hints(&title, &[(Command::Comment, "comment"), (Command::Ask, "question")]);
        }
    }

    /// `c`/`?` on an artifact: the focused Brief section, else the Map's selected node. False
    /// when neither has the focus, so the key goes to the diff.
    pub fn artifact_key(&mut self, mode: ComposerMode) -> bool {
        if self.layout.is_open(Overlay::Map)
            && !self.diagram.lab_on
            && let Some(n) = self.diagram.selected.clone()
        {
            self.comment_on_node(&n, mode);
            return true;
        }
        let brief_visible = self.reader_tab() == ReaderTab::Overview;
        let still = self.brief.focus_at.as_ref() == Some(&self.reader_spot());
        match self.brief.focus.clone() {
            Some(id)
                if still
                    && brief_visible
                    && self
                        .brief_doc()
                        .is_some_and(|d| d.section(&id).is_some() && self.brief.depth.shows(d, &id)) =>
            {
                self.compose_on_section_selection(&id, mode);
                true
            }
            _ => {
                self.brief.focus = None;
                false
            }
        }
    }

    /// Opens the composer on Brief section `id`; `quote` is selected text in it.
    pub fn comment_on_section(&mut self, id: &str, quote: Option<String>, mode: ComposerMode) {
        let Some(doc) = self.brief_doc() else { return };
        let Some(sec) = doc.section(id) else { return };
        let title = rain_overview::brief::section_title(doc, id);
        let quote = quote.filter(|q| !q.trim().is_empty()).unwrap_or_else(|| sec.title.to_owned());
        self.brief.focus = Some(id.to_owned());
        self.brief.focus_at = Some(self.reader_spot());
        self.open_artifact(
            Target {
                kind: TargetKind::Brief,
                section: Some(id.to_owned()),
                quote: Some(quote),
                ..Target::default()
            },
            title,
            mode,
        );
    }

    /// Opens the composer on Map node `node` of the view on screen.
    pub fn comment_on_node(&mut self, node: &str, mode: ComposerMode) {
        let label = self
            .overview
            .as_ref()
            .and_then(|l| l.document.graph.nodes.iter().find(|n| n.id == node))
            .map_or_else(|| node.to_owned(), |n| n.label.clone());
        let view = self
            .overview
            .as_ref()
            .and_then(|l| l.targets.get(self.diagram.target))
            .and_then(|t| t.view.clone());
        self.open_artifact(
            Target {
                kind: TargetKind::Node,
                node: Some(node.to_owned()),
                view,
                quote: Some(label.clone()),
                ..Target::default()
            },
            format!("Map › {label}"),
            mode,
        );
    }

    /// Opens the composer on note `id` (stored or the overview's).
    pub fn comment_on_note(&mut self, id: &str, mode: ComposerMode) {
        let Some(n) = self.note(id) else { return };
        let title = match n.title.as_deref().filter(|t| !t.trim().is_empty()) {
            Some(t) => format!("Note › {t}"),
            None if n.kind == rain_core::NoteKind::Story => "Note › Story".into(),
            None => format!("Note › {}", n.key()),
        };
        self.open_artifact(
            Target {
                kind: TargetKind::Note,
                note: Some(id.to_owned()),
                ..Target::default()
            },
            title,
            mode,
        );
    }

    fn open_artifact(&mut self, target: Target, title: String, mode: ComposerMode) {
        self.brief.composer = Some(ArtifactDraft { target, title, mode });
        self.brief.edit = TextEdit::default();
        self.brief.edit.focused = true;
        self.status = match mode {
            ComposerMode::Comment => "Comment · Ctrl+Enter sends · Esc cancels".into(),
            ComposerMode::Question => "Question · Claude answers here · Ctrl+Enter sends".into(),
        };
    }

    pub fn set_artifact_mode(&mut self, mode: ComposerMode) {
        if let Some(c) = &mut self.brief.composer {
            c.mode = mode;
            self.brief.edit.focused = true;
        }
    }

    pub fn cancel_artifact(&mut self) -> bool {
        let open = self.brief.composer.take().is_some();
        self.brief.edit = TextEdit::default();
        open
    }

    /// Posts the composer's text on its artifact: a comment, or a question (also when the text
    /// mentions `@claude`) whose answer is queued and announced to the agent.
    pub fn submit_artifact(&mut self, body: String) {
        let Some(c) = self.brief.composer.take() else { return };
        self.brief.edit = TextEdit::default();
        let question = c.mode == ComposerMode::Question || body.contains("@claude");
        let file_path = match c.target.kind {
            TargetKind::Brief => BRIEF_PATH.to_owned(),
            TargetKind::Node => MAP_PATH.to_owned(),
            TargetKind::Note => note_path(c.target.note.as_deref().unwrap_or_default()),
            _ => return,
        };
        let target = c.target.clone();
        let id = self.mutate(|s| {
            let snapshot = ops::artifact_snapshot(s, &target);
            ops::add_thread_with(
                s,
                "",
                &file_path,
                Anchor::Line { side: Side::New, line: 1 },
                &body,
                None,
                snapshot,
                ThreadExtra {
                    kind: Some(if question { ThreadKind::Question } else { ThreadKind::Comment }),
                    target: Some(target.clone()),
                    ..ThreadExtra::default()
                },
            )
        });
        if question {
            self.shared.push_event(Event {
                at: rain_comments::clock::now_iso(),
                kind: EventKind::Ask,
                thread: Some(id.clone()),
                data: serde_json::json!({ "question": body, "target": target, "title": c.title }),
                ..Event::default()
            });
        }
        self.focused_thread = Some(id.clone());
        self.expanded.insert(id);
        self.status = if question {
            format!("Question on {} sent · waiting for an answer", c.title)
        } else {
            format!("Comment on {} saved", c.title)
        };
    }

    /// Open and addressed discussions on Brief section `id`, oldest first.
    pub fn section_threads(&self, id: &str) -> Vec<&Thread> {
        self.artifact_threads(TargetKind::Brief)
            .filter_map(|(t, target)| (target.section.as_deref() == Some(id)).then_some(t))
            .collect()
    }

    /// Open and addressed discussions on a Map node, oldest first.
    pub fn node_threads(&self, node: &str) -> Vec<&Thread> {
        self.artifact_threads(TargetKind::Node)
            .filter_map(|(t, target)| (target.node.as_deref() == Some(node)).then_some(t))
            .collect()
    }

    /// Open and addressed discussions on a note, oldest first.
    pub fn note_threads(&self, id: &str) -> Vec<&Thread> {
        self.artifact_threads(TargetKind::Note)
            .filter_map(|(t, target)| (target.note.as_deref() == Some(id)).then_some(t))
            .collect()
    }

    /// Active discussions and their targets, in session order.
    pub(super) fn artifact_threads(&self, kind: TargetKind) -> impl Iterator<Item = (&Thread, &Target)> {
        self.mirror.threads.iter().filter_map(move |thread| {
            let target = thread.target.as_ref()?;
            (target.kind == kind && matches!(thread.state, ThreadState::Open | ThreadState::Addressed)).then_some((thread, target))
        })
    }

    /// Where an artifact thread sits, as its card and readback name it.
    pub fn artifact_title(&self, t: &Thread) -> String {
        let Some(target) = &t.target else { return t.file_path.clone() };
        match target.kind {
            TargetKind::Brief => {
                let id = target.section.as_deref().unwrap_or_default();
                match self.brief_doc().filter(|d| d.section(id).is_some()) {
                    Some(d) => rain_overview::brief::section_title(d, id),
                    None => format!("Brief › {id} (removed)"),
                }
            }
            TargetKind::Node => {
                let id = target.node.as_deref().unwrap_or_default();
                let label = self
                    .overview
                    .as_ref()
                    .and_then(|l| l.document.graph.nodes.iter().find(|n| n.id == id))
                    .map_or_else(|| id.to_owned(), |n| n.label.clone());
                format!("Map › {label}")
            }
            TargetKind::Note => match target.note.as_deref().and_then(|id| self.note(id)) {
                Some(n) => match n.title.as_deref().filter(|x| !x.trim().is_empty()) {
                    Some(x) => format!("Note › {x}"),
                    None => format!("Note › {}", if n.key().is_empty() { "Story".to_owned() } else { n.key() }),
                },
                None => "Note (removed)".into(),
            },
            TargetKind::Pr => "Review (whole change)".into(),
            _ => t.file_path.clone(),
        }
    }

    /// Brief threads whose section is gone: shown at the end of the card with their snapshot.
    pub fn orphaned_brief_threads(&self) -> Vec<&Thread> {
        self.artifact_threads(TargetKind::Brief)
            .filter_map(|(thread, target)| {
                let section = target.section.as_deref().and_then(|id| self.brief_doc()?.section(id));
                (thread.orphan.is_some() || section.is_none()).then_some(thread)
            })
            .collect()
    }

    /// "Refresh brief": asks the agent, through the event stream, for a brief against the diff on
    /// screen.
    pub fn refresh_brief(&mut self, _tx: &mut Tx) {
        let shas: Vec<_> = self
            .mirror
            .repos
            .iter()
            .map(|r| serde_json::json!({ "repo": r.id, "sha": r.target }))
            .collect();
        self.shared.push_event(Event {
            at: rain_comments::clock::now_iso(),
            kind: EventKind::Brief,
            data: serde_json::json!({ "request": "refresh", "loaded": shas }),
            ..Event::default()
        });
        self.shared.notify_waiters();
        self.status = "Asked the agent for a brief against the loaded commits".into();
    }

    /// Whether file `key` is a real change (not a group a reviewer accepts unread).
    pub fn is_noise(&self, key: &str) -> bool {
        self.brief.noise.contains(key)
            || matches!(
                self.tags.get(key),
                Some(FileTag::Generated | FileTag::FormattingOnly | FileTag::Ignored)
            )
    }
}

/// The brief the `brief` and `map` scenes show, written for the story fixture.
const SCENE_BRIEF: &str = include_str!("../../../../fixtures/brief/story.json");

impl App {
    /// Scenes: the story brief on the Overview with a comment on `how.2` and an answered
    /// question on `how.1`, `how.2` focused, with a Question composer under it when asked.
    pub(crate) fn scene_brief(&mut self, composer: bool) {
        let Ok(mut doc) = serde_json::from_str::<BriefDoc>(SCENE_BRIEF) else {
            return;
        };
        doc.assign_ids();
        self.mutate(|s| {
            s.brief = Some(doc);
            s.bump_brief();
        });
        self.comment_on_section("how.2", Some("same unit of work".into()), ComposerMode::Comment);
        self.submit_artifact("Is the payment saved in this unit of work too, or only the voucher?".into());
        self.comment_on_section("how.1", None, ComposerMode::Question);
        self.submit_artifact("Where is a negative amount rejected?".into());
        if let Some(q) = self.mirror.threads.last().map(|t| t.id.clone()) {
            self.mutate(|s| {
                ops::reply(
                    s,
                    &q,
                    "In `VouchersController.cs:23`: amounts ≤ 0 return 400 before the service is called.",
                    Some("claude"),
                )
            });
        }
        self.focus_section("how.2");
        self.comment_on_section("how.2", None, ComposerMode::Question);
        if !composer {
            self.cancel_artifact();
        }
        self.set_reader_tab(ReaderTab::Overview);
        self.set_overview_depth(OverviewDepth::Detailed);
        self.status.clear();
    }

    /// Scene: the Map open on the story overview, a node selected with a thread, one of its files
    /// viewed.
    pub(crate) fn scene_map(&mut self) {
        self.scene_brief(false);
        if let Some(g) = self.index_of("server/src/Services/VoucherService.cs") {
            self.set_viewed(g, true);
        }
        self.toggle_map();
        self.diagram.selected = Some("voucher-service".into());
        self.comment_on_node("voucher-service", ComposerMode::Comment);
        self.submit_artifact("Could this record the voucher asynchronously?".into());
        self.status.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_lines_answer_by_range_and_side() {
        let shown: Shown = vec![("a.cs".into(), vec![3, 4], vec![10, 11, 12])];
        assert!(shows(&shown, "a.cs", Side::New, (12, 20)));
        assert!(shows(&shown, "a.cs", Side::New, (1, 10)));
        assert!(!shows(&shown, "a.cs", Side::New, (13, 20)));
        assert!(shows(&shown, "a.cs", Side::Old, (4, 4)));
        assert!(!shows(&shown, "b.cs", Side::New, (10, 10)));
    }
}

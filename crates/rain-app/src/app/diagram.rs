//! The Map overlay: the overview's diagrams over the reader, nodes shaded by how much of their
//! files is viewed, badged with their threads, and commentable.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rain_core::command::Command;
use rain_core::keymap::{Chord, ChordKey};
use rain_core::overview::{GraphLens, GraphRevision, OverviewDiagrams, RenderTarget};
use rain_core::{Side, TargetKind};
use rain_diagram::{DiagramEvent, ItemId, Layout, NodeMark, Zoom};
use rain_diffview::LineRef;
use rain_lab::{Lab, Tick, motion::FRAME};
use rune::Tx;

use super::App;
use super::layout::Overlay;

pub(crate) const MAP_SCROLL: &str = "diagram";

pub struct DiagramPage {
    pub target: usize,
    /// Default graph for the Overview, independent of the active Map tab.
    pub primary: usize,
    pub zoom: Zoom,
    pub hover: Option<ItemId>,
    /// The node the side pane shows and `c`/`?` comment on: set only by pressing a node.
    pub selected: Option<String>,
    /// The diagram body's width when last laid out; a change re-fits.
    pub seen_width: f32,
    pub(crate) scroll: Rc<Cell<[f32; 2]>>,
    /// The overview's animated diagrams, read when it loads; each lays itself out the first
    /// time its tab shows.
    pub lab: Option<Lab>,
    /// The registry indices of the styles the overview carries, in tab order.
    pub lab_styles: Vec<usize>,
    /// What `lab` was read from, so a reload with the same diagrams keeps it.
    lab_source: Option<OverviewDiagrams>,
    /// An animated diagram's tab is showing rather than a view of the graph.
    pub lab_on: bool,
    /// Its canvas as last laid out.
    pub lab_size: [f32; 2],
}

impl Default for DiagramPage {
    fn default() -> DiagramPage {
        DiagramPage {
            target: 0,
            primary: 0,
            zoom: Zoom::Fit,
            hover: None,
            selected: None,
            seen_width: 0.0,
            scroll: Rc::default(),
            lab: None,
            lab_styles: Vec::new(),
            lab_source: None,
            lab_on: false,
            lab_size: [0.0, 0.0],
        }
    }
}

/// One Map tab: an animated diagram (a registry index) or a view of the graph (a target).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapTab {
    Lab(usize),
    View(usize),
}

impl App {
    pub fn has_map(&self) -> bool {
        !self.diagram.lab_styles.is_empty() || (0..self.diagram_layouts.len()).any(|i| self.has_graph_target(i))
    }

    /// Named flow targets come from the graph's own flows. An unscoped flow
    /// view can also use the first flow, provided one exists.
    pub(super) fn has_graph_target(&self, i: usize) -> bool {
        let Some(overview) = &self.overview else { return false };
        overview
            .targets
            .get(i)
            .is_some_and(|t| t.lens != GraphLens::DataFlow || !overview.document.graph.flows.is_empty())
    }

    pub(super) fn map_target(&self, tab: MapTab) -> Option<&RenderTarget> {
        let MapTab::View(i) = tab else { return None };
        self.overview.as_ref()?.targets.get(i)
    }

    pub(super) fn resolve_map_tab(&self, tab: MapTab, target: Option<&RenderTarget>) -> Option<MapTab> {
        match tab {
            MapTab::Lab(style) => self.diagram.lab_styles.contains(&style).then_some(tab),
            MapTab::View(i) => {
                let targets = &self.overview.as_ref()?.targets;
                let target = target?;
                let i = if targets.get(i) == Some(target) {
                    i
                } else {
                    targets.iter().position(|t| t == target)?
                };
                self.has_graph_target(i).then_some(MapTab::View(i))
            }
        }
    }

    /// Graph layout, cached once per target and shared by the Overview and Map.
    pub fn map_layout(&self, i: usize) -> Option<&Layout> {
        let overview = self.overview.as_ref()?;
        let target = overview.targets.get(i)?;
        self.diagram_layouts
            .get(i)?
            .get_or_init(|| rain_diagram::render(&overview.document.graph, target))
            .as_ref()
    }

    /// The Map's tabs in order: the animated diagrams, then the graph's views that draw.
    pub fn map_tabs(&self) -> Vec<MapTab> {
        let labs = self.diagram.lab_styles.iter().map(|&i| MapTab::Lab(i));
        let views = (0..self.diagram_layouts.len())
            .filter(|&i| self.has_graph_target(i))
            .map(MapTab::View);
        labs.chain(views).collect()
    }

    /// Opens a preview's own tab without losing the Overview scroll position.
    pub fn expand_overview_diagram(&mut self, tab: MapTab) {
        let from = self.history_location();
        self.remember_jump(from, None);
        self.brief.map_return_scroll = self.brief.peek.scroll();
        self.close_peek();
        self.close_map_pane();
        self.pick_map_tab(tab);
        self.open_overlay(Overlay::Map);
    }

    pub fn map_tab(&self) -> MapTab {
        match &self.diagram.lab {
            Some(l) if self.diagram.lab_on => MapTab::Lab(l.style_index()),
            _ => MapTab::View(self.diagram.target),
        }
    }

    /// Reads the overview's animated diagrams; the same ones again keep their lab and tab. A
    /// first set opens the Map on its first diagram.
    pub(crate) fn rebuild_map_lab(&mut self) {
        let src = self.overview.as_ref().and_then(|l| l.document.diagrams.clone());
        let d = &mut self.diagram;
        if src == d.lab_source && (d.lab.is_some() || src.is_none()) {
            return;
        }
        let fresh = d.lab_source.is_none();
        d.lab_source = src;
        d.lab = None;
        d.lab_styles.clear();
        if let Some(src) = &d.lab_source {
            let (data, styles) = rain_lab::review_diagrams(src);
            if let Some(&first) = styles.first() {
                d.lab = Some(Lab::over(data, first));
                d.lab_styles = styles;
            }
        }
        d.lab_on = d.lab.is_some() && (fresh || d.lab_on);
    }

    /// The animated diagram's canvas was laid out at `size`; a new size lays it out again.
    pub fn map_lab_resized(&mut self, size: [f32; 2]) {
        let old = self.diagram.lab_size;
        if (size[0] - old[0]).abs() >= 1.0 || (size[1] - old[1]).abs() >= 1.0 {
            self.diagram.lab_size = size;
        }
    }

    /// Shows animated diagram `style` (a registry index), from its start.
    pub fn pick_map_lab(&mut self, style: usize) {
        let Some(lab) = &mut self.diagram.lab else { return };
        if !self.diagram.lab_styles.contains(&style) {
            return;
        }
        if lab.style_index() != style || !self.diagram.lab_on {
            lab.select(style);
        }
        self.diagram.lab_on = true;
        self.diagram.hover = None;
    }

    pub(crate) fn goto_map_tab(&mut self, tab: MapTab) {
        if self.map_tab() != tab {
            let from = self.history_location();
            self.remember_jump(from, None);
            self.pick_map_tab(tab);
        }
    }

    pub fn pick_map_tab(&mut self, t: MapTab) {
        match t {
            MapTab::Lab(i) => self.pick_map_lab(i),
            MapTab::View(i) => self.pick_map_view(i),
        }
    }

    /// One frame of a playing diagram on the Map: its values move without a new view. Off the
    /// Map, or on another tab, it pauses and asks for nothing.
    pub(crate) fn map_lab_poll(&mut self, tx: &mut Tx) -> bool {
        let shown = self.diagram.lab_on && self.layout.is_open(Overlay::Map) && self.phase == super::Phase::Ready;
        let Some(lab) = &mut self.diagram.lab else { return false };
        if !lab.playing() {
            return false;
        }
        if !shown {
            lab.pause();
            return true;
        }
        match lab.tick(self.rest.clock) {
            Tick::Idle => false,
            Tick::Moved | Tick::Stepped => {
                tx.wake_after(FRAME);
                false
            }
            Tick::Ended => true,
        }
    }

    /// Keys on an animated diagram: Space plays or pauses, Left and Right step, Home restarts.
    pub(crate) fn map_lab_key(&mut self, chord: Option<Chord>) -> bool {
        let Some(c) = chord.filter(|c| !c.ctrl && !c.alt && !c.shift) else {
            return false;
        };
        if !self.diagram.lab_on || self.layout.top() != Some(Overlay::Map) {
            return false;
        }
        let Some(lab) = &mut self.diagram.lab else { return false };
        match c.key {
            ChordKey::Space => lab.toggle(),
            ChordKey::Left => lab.step_by(false),
            ChordKey::Right => lab.step_by(true),
            ChordKey::Home => lab.restart(),
            _ => return false,
        }
        true
    }

    /// `m` and the toolbar's Map button; opens fitted to the window.
    pub fn toggle_map(&mut self) {
        if !self.has_map() {
            self.status = "No overview diagram for this session".into();
            return;
        }
        let from = self.history_location();
        self.remember_jump(from, None);
        if self.toggle_overlay(Overlay::Map) {
            self.diagram.zoom = Zoom::Fit;
            self.status = crate::keys::with_hints(
                "Map · click a node to select it · click it again to open its first hunk",
                &[(Command::Comment, "comment"), (Command::Ask, "question")],
            );
        }
    }

    /// Runs a jump the reader didn't ask for (a deferred goto, a restored place): an open Map
    /// stays open, at its place among the overlays.
    pub(crate) fn keep_map(&mut self, jump: impl FnOnce(&mut App)) {
        let at = self.layout.overlays.iter().position(|o| *o == Overlay::Map);
        jump(self);
        if let Some(i) = at
            && !self.layout.is_open(Overlay::Map)
        {
            let i = i.min(self.layout.overlays.len());
            self.layout.overlays.insert(i, Overlay::Map);
        }
    }

    /// The Map body was laid out `w` points wide: a new width fits the diagram again.
    pub fn map_resized(&mut self, w: f32) {
        if (w - self.diagram.seen_width).abs() >= 1.0 {
            self.diagram.seen_width = w;
            self.diagram.zoom = Zoom::Fit;
        }
    }

    pub fn pick_map_view(&mut self, i: usize) {
        self.diagram.target = i;
        self.diagram.hover = None;
        self.diagram.zoom = Zoom::Fit;
        self.diagram.lab_on = false;
        if let Some(l) = &mut self.diagram.lab {
            l.pause();
        }
    }

    /// `}` / `{`: the next or previous Map tab, wrapping round.
    pub fn step_map_view(&mut self, forward: bool) {
        if !self.layout.is_open(Overlay::Map) || !self.has_map() {
            self.status = "Map views: m opens the Map".into();
            return;
        }
        let tabs = self.map_tabs();
        let at = tabs.iter().position(|&t| t == self.map_tab()).unwrap_or(0);
        let n = tabs.len();
        let next = if forward { (at + 1) % n } else { (at + n - 1) % n };
        self.goto_map_tab(tabs[next]);
    }

    /// The side pane's ✕ and Escape: the selection goes and stays gone until a node is pressed.
    pub fn close_map_pane(&mut self) -> bool {
        self.diagram.selected.take().is_some()
    }

    /// Each node's share of viewed files and count of open or addressed discussions.
    pub fn map_marks(&self) -> BTreeMap<String, NodeMark> {
        let Some(l) = &self.overview else { return BTreeMap::new() };
        let mut marks: BTreeMap<_, _> = l
            .document
            .graph
            .nodes
            .iter()
            .map(|n| {
                let files = n.files.iter().filter_map(|f| self.index_of(&f.path));
                let (viewed, total) = files.fold((0, 0usize), |(v, count), file| (v + usize::from(self.is_viewed(file)), count + 1));
                let viewed = if total == 0 { 0.0 } else { viewed as f32 / total as f32 };
                (n.id.clone(), NodeMark { viewed, threads: 0 })
            })
            .collect();
        for (_, target) in self.artifact_threads(TargetKind::Node) {
            if let Some(mark) = target.node.as_ref().and_then(|id| marks.get_mut(id)) {
                mark.threads += 1;
            }
        }
        marks
    }

    /// The first cited file in this diff, with its starting line when supplied.
    fn diagram_target(&self, e: &DiagramEvent) -> Option<(usize, Option<LineRef>)> {
        let graph = &self.overview.as_ref()?.document.graph;
        let files = match e {
            DiagramEvent::Node(id) => &graph.nodes.iter().find(|n| &n.id == id)?.files,
            DiagramEvent::Edge(id) => &graph.edges.iter().find(|edge| &edge.id == id)?.files,
            DiagramEvent::Message { flow, id } => {
                let flow = graph.flows.iter().find(|f| &f.id == flow)?;
                &flow.messages.iter().find(|m| &m.id == id)?.files
            }
            DiagramEvent::Table(t) | DiagramEvent::Column { table: t, .. } | DiagramEvent::Index { table: t, .. } => {
                &graph.data_model.as_ref()?.tables.iter().find(|table| &table.id == t)?.files
            }
            _ => return None,
        };
        files.iter().find_map(|r| {
            let file = self.index_of(&r.path)?;
            let side = if r.revision == Some(GraphRevision::Base) {
                Side::Old
            } else {
                Side::New
            };
            Some((file, r.start_line.map(|n| LineRef::new(side, n))))
        })
    }

    /// A hover only lights; pressing a node selects it for the side pane and `c`/`?` (pressing
    /// it again opens its first cited hunk); pressing any other item opens its first cited hunk.
    pub fn diagram_event(&mut self, e: DiagramEvent, tx: &mut Tx) {
        match e {
            DiagramEvent::Hover(h) => self.diagram.hover = h,
            DiagramEvent::Zoom(z) => self.diagram.zoom = Zoom::Custom(z),
            DiagramEvent::Node(id) if self.diagram.selected.as_deref() != Some(id.as_str()) => {
                self.diagram.selected = Some(id);
            }
            _ => self.open_refs(&e, tx),
        }
    }

    /// Opens the first hunk node `id` cites (the picker's node rows).
    pub fn open_node(&mut self, id: String, tx: &mut Tx) {
        self.open_refs(&DiagramEvent::Node(id), tx);
    }

    /// Opens the first hunk the selected node cites.
    pub fn open_selected_node(&mut self, tx: &mut Tx) {
        if let Some(id) = self.diagram.selected.clone() {
            self.open_refs(&DiagramEvent::Node(id), tx);
        }
    }

    fn open_refs(&mut self, e: &DiagramEvent, tx: &mut Tx) {
        let Some((file, line)) = self.diagram_target(e) else {
            self.status = format!("{e:?} cites no file in this diff");
            return;
        };
        match line {
            Some(at) => self.goto_line(file, at, tx),
            None => self.goto_file(file, tx),
        }
        self.status = format!("From the diagram: {}", self.keys[file]);
    }
}

//! Back and Forward record explicit jumps. Ordinary caret movement and scrolling change only the current view.

use std::collections::VecDeque;

use rain_core::overview::RenderTarget;
use rain_diagram::Zoom;
use rain_diffview::{ReadingPosition, SCROLL_KEY};
use rune::Tx;

use super::{App, MAP_SCROLL, MapTab, Overlay, OverviewDepth, ReaderTab, board::Pick};

const LIMIT: usize = 50;

#[derive(Default)]
pub(super) struct History {
    back: VecDeque<Location>,
    forward: VecDeque<Location>,
    pub(super) restoring: bool,
    revision: u64,
}

pub(super) enum Location {
    Changes {
        key: String,
        local: usize,
        place: ReadingPosition,
    },
    Card(Pick),
    Overview {
        scroll: Option<f32>,
        section: Option<String>,
        thread: Option<String>,
        depth: OverviewDepth,
    },
    Map {
        tab: MapTab,
        target: Option<RenderTarget>,
        scroll: [f32; 2],
        reader: ReaderTab,
        zoom: Zoom,
        node: Option<String>,
        return_scroll: Option<f32>,
    },
}

impl History {
    fn stack(&self, back: bool) -> &VecDeque<Location> {
        if back { &self.back } else { &self.forward }
    }

    fn stack_mut(&mut self, back: bool) -> &mut VecDeque<Location> {
        if back { &mut self.back } else { &mut self.forward }
    }

    fn push(&mut self, back: bool, place: Location) {
        self.revision += 1;
        let stack = self.stack_mut(back);
        if stack.len() == LIMIT {
            stack.pop_front();
        }
        stack.push_back(place);
    }
}

impl Location {
    pub(super) fn position_in(&self, file: &str) -> Option<ReadingPosition> {
        match self {
            Self::Changes { key, place, .. } if key == file => Some(*place),
            _ => None,
        }
    }

    fn reachable(&self, app: &App) -> bool {
        match self {
            Self::Changes { key, .. } => app.index_of(key).is_some(),
            Self::Card(_) => app.single_mode(),
            Self::Overview { .. } => true,
            Self::Map { tab, target, .. } => app.resolve_map_tab(*tab, target.as_ref()).is_some(),
        }
    }

    fn is_current(&self, app: &App) -> bool {
        if app.layout.is_open(Overlay::Map) {
            return matches!(self, Self::Map { tab, target, node, zoom, scroll, .. }
                if app.resolve_map_tab(*tab, target.as_ref()) == Some(app.map_tab())
                    && *node == app.diagram.selected && *zoom == app.diagram.zoom && *scroll == app.diagram.scroll.get());
        }
        match self {
            Self::Changes { key, place, .. } if app.on_changes() => app
                .active()
                .reading_position()
                .is_some_and(|(l, now)| app.keys.get(app.global(l)) == Some(key) && place.same_place(now)),
            Self::Card(p) => app.on_changes() && app.single_mode() && app.board.pick == *p,
            Self::Overview {
                section,
                thread,
                depth,
                scroll,
            } if app.reader_tab() == ReaderTab::Overview => {
                *section == app.brief.focus
                    && *thread == app.focused_thread
                    && *depth == app.brief.depth
                    && (scroll.unwrap_or(0.0) - app.brief.peek.scroll().unwrap_or(0.0)).abs() < 1.0
            }
            _ => false,
        }
    }
}

impl App {
    pub(super) fn on_changes(&self) -> bool {
        self.reader_tab() == ReaderTab::Changes && !self.layout.is_open(Overlay::Map)
    }

    pub(super) fn history_location(&self) -> Option<Location> {
        if self.layout.is_open(Overlay::Map) {
            return Some(Location::Map {
                tab: self.map_tab(),
                target: self.map_target(self.map_tab()).cloned(),
                scroll: self.diagram.scroll.get(),
                reader: self.reader_tab(),
                zoom: self.diagram.zoom,
                node: self.diagram.selected.clone(),
                return_scroll: self.brief.map_return_scroll,
            });
        }
        if self.reader_tab() == ReaderTab::Overview {
            return Some(Location::Overview {
                scroll: self.brief.peek.scroll(),
                section: self.brief.focus.clone(),
                thread: self.focused_thread.clone(),
                depth: self.brief.depth,
            });
        }
        if let Some((l, place)) = self.active().reading_position() {
            return Some(Location::Changes {
                key: self.keys.get(self.global(l))?.clone(),
                local: l,
                place,
            });
        }
        self.single_mode().then_some(Location::Card(self.board.pick))
    }

    pub(super) fn remember_jump(&mut self, from: Option<Location>, tx: Option<&mut Tx>) {
        let history = &mut self.board.history;
        if history.restoring {
            return;
        }
        history.forward.clear();
        if let Some(from) = from {
            let was_diff = matches!(from, Location::Changes { .. });
            history.push(true, from);
            if was_diff && let Some(tx) = tx {
                self.measure_history_anchor(true, tx);
            }
        }
    }

    fn measure_history_anchor(&self, back: bool, tx: &mut Tx) {
        let revision = self.board.history.revision;
        tx.read_anchor("diff/scroll/rows", move |s: &mut App, anchor, _| {
            let history = &mut s.board.history;
            if history.revision == revision
                && let Some((row, inset)) = anchor
                && let Some(Location::Changes { local, place, .. }) = history.stack_mut(back).back_mut()
            {
                place.measure_anchor(*local, &row, inset);
            }
        });
    }

    /// The most recent different file still available in the picker.
    pub(crate) fn previous_file(&self) -> Option<usize> {
        let current = self.current();
        self.board.history.back.iter().rev().find_map(|place| {
            let Location::Changes { key, .. } = place else { return None };
            self.index_of(key).filter(|&g| Some(g) != current)
        })
    }

    /// Whether this direction has a reachable stop other than the current location.
    pub(crate) fn can_jump_history(&self, back: bool) -> bool {
        self.board
            .history
            .stack(back)
            .iter()
            .rev()
            .any(|place| place.reachable(self) && !place.is_current(self))
    }

    /// Traverses history, discarding missing destinations and stops already on screen.
    pub(crate) fn jump_history(&mut self, back: bool, tx: &mut Tx) {
        while let Some(place) = self.board.history.stack_mut(back).pop_back() {
            if !place.reachable(self) || place.is_current(self) {
                continue;
            }
            if let Some(from) = self.history_location() {
                let was_diff = matches!(from, Location::Changes { .. });
                self.board.history.push(!back, from);
                if was_diff {
                    self.measure_history_anchor(!back, tx);
                }
            }
            self.restore_location(place, tx);
            let direction = if back { "Back" } else { "Forward" };
            let target = match self.reader_tab() {
                _ if self.layout.is_open(Overlay::Map) => "Map",
                ReaderTab::Overview => "Overview",
                _ => self.current().map_or("Changes", |g| self.keys[g].as_str()),
            };
            self.status = format!("{direction}: {target}");
            return;
        }
        self.status = if back { "No earlier place" } else { "No later place" }.into();
    }

    fn restore_location(&mut self, place: Location, tx: &mut Tx) {
        self.close_peek();
        match place {
            Location::Changes { key, place, .. } => {
                let Some(g) = self.index_of(&key) else { return };
                self.prepare_file(g, tx);
                let Some(l) = self.local(g) else { return };
                self.active_mut().restore_reading_position(l, place, SCROLL_KEY, tx);
                self.focused_thread = None;
            }
            Location::Card(p) => {
                self.set_reader_tab(ReaderTab::Changes);
                self.show_pick(p);
            }
            Location::Overview {
                scroll,
                section,
                thread,
                depth,
            } => {
                self.set_reader_tab(ReaderTab::Overview);
                self.set_overview_depth(depth);
                self.brief.focus = None;
                if let Some(id) = section.filter(|id| self.brief_doc().is_some_and(|d| d.section(id).is_some())) {
                    self.focus_section(&id);
                }
                self.focused_thread = thread.filter(|id| rain_comments::ops::thread(&self.mirror, id).is_some());
                self.brief.map_return_scroll = None;
                tx.scroll_to_y("overview", scroll.unwrap_or(0.0));
            }
            Location::Map {
                tab,
                target,
                scroll,
                reader,
                zoom,
                node,
                return_scroll,
            } => {
                let Some(tab) = self.resolve_map_tab(tab, target.as_ref()) else {
                    return;
                };
                self.set_reader_tab(reader);
                self.pick_map_tab(tab);
                self.diagram.zoom = zoom;
                self.diagram.selected = node.filter(|id| {
                    self.overview
                        .as_ref()
                        .is_some_and(|o| o.document.graph.nodes.iter().any(|n| n.id == *id))
                });
                self.brief.map_return_scroll = return_scroll;
                self.open_overlay(Overlay::Map);
                tx.scroll_to_instant(MAP_SCROLL, scroll[0], scroll[1]);
            }
        }
    }
}

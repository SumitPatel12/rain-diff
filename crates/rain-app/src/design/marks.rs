use rune::{Drag, Phase};

type Point = [f32; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tool {
    #[default]
    Inspect,
    Horizontal,
    Vertical,
}

impl Tool {
    fn axis(self) -> Option<usize> {
        match self {
            Self::Horizontal => Some(1),
            Self::Vertical => Some(0),
            Self::Inspect => None,
        }
    }
}

/// Guides use window coordinates in logical points. A drag edits a draft until release.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    pub(super) tool: Tool,
    pub(super) snap: bool,
    placed: Vec<Mark>,
    selected: Option<usize>,
    drag: Option<Gesture>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mark {
    /// The axis perpendicular to the line.
    pub(super) axis: usize,
    pub(super) at: f32,
}

#[derive(Clone, Copy, Debug)]
struct Gesture {
    start: f32,
    original: f32,
    draft: Mark,
}

/// Round to the grid in logical points, then keep the coordinate in the window.
fn align(value: f32, grid: u8, max: f32) -> f32 {
    let step = f32::from(grid);
    let value = if grid == 0 { value } else { (value / step).round() * step };
    value.clamp(0., max)
}

impl Marks {
    pub(super) fn set_tool(&mut self, tool: Tool) -> bool {
        if self.tool == tool {
            return false;
        }
        self.tool = tool;
        self.selected = None;
        self.drag = None;
        true
    }

    pub(super) fn cancel_drag(&mut self) -> bool {
        self.drag.take().is_some()
    }

    fn grid(&self, grid: u8) -> u8 {
        if self.snap { grid } else { 0 }
    }

    pub(super) fn guide_preview(&self, point: Option<Point>, size: Point, grid: u8) -> Option<Mark> {
        if self.drag.is_some() {
            return None;
        }
        let axis = self.tool.axis()?;
        let p = point?;
        if (0..2).any(|i| p[i] < 0. || p[i] > size[i]) {
            return None;
        }
        Some(Mark {
            axis,
            at: align(p[axis], self.grid(grid), size[axis]),
        })
    }

    pub(super) fn visible(&self) -> impl Iterator<Item = (Mark, bool)> + '_ {
        self.placed
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, mark)| {
                let selected = self.selected == Some(i);
                (!selected || self.drag.is_none()).then_some((mark, selected))
            })
            .chain(self.drag.iter().map(|drag| (drag.draft, true)))
    }

    pub(super) fn drag(&mut self, event: &Drag, size: Point, grid: u8) -> bool {
        if event.cancelled() {
            return self.cancel_drag();
        }
        let Some(axis) = self.tool.axis() else { return false };
        let p = event.window[axis];
        let grid = self.grid(grid);
        if event.phase == Phase::Down {
            self.selected = if event.press_mods.shift {
                None
            } else {
                self.placed
                    .iter()
                    .rposition(|mark| mark.axis == axis && mark.at <= size[axis] && (p - mark.at).abs() <= 3.)
            };
            let original = self.selected.map_or(p, |i| self.placed[i].at);
            let at = self.selected.map_or_else(|| align(p, grid, size[axis]), |i| self.placed[i].at);
            self.drag = Some(Gesture {
                start: p,
                original,
                draft: Mark { axis, at },
            });
            return true;
        }

        let Some(drag) = &mut self.drag else { return false };
        let distance = p - drag.start;
        let at = if self.selected.is_some() && distance == 0. {
            drag.original
        } else {
            align(drag.original + distance, grid, size[axis])
        };
        let changed = drag.draft.at != at;
        drag.draft.at = at;
        if event.phase == Phase::Up {
            let mark = drag.draft;
            self.drag = None;
            if let Some(i) = self.selected {
                self.placed[i] = mark;
            } else {
                self.selected = Some(self.placed.len());
                self.placed.push(mark);
            }
            return true;
        }
        changed
    }

    pub(super) fn delete(&mut self, all: bool) -> bool {
        let cancelled = self.cancel_drag();
        let selected = self.selected.take();
        if all {
            let any = !self.placed.is_empty();
            self.placed.clear();
            cancelled || any
        } else if let Some(i) = selected {
            self.placed.remove(i);
            true
        } else {
            cancelled
        }
    }

    pub(super) fn nudge(&mut self, axis: usize, delta: f32, size: Point) -> bool {
        let Some(i) = self.selected.filter(|_| self.drag.is_none()) else {
            return false;
        };
        let mark = &mut self.placed[i];
        if mark.axis != axis {
            return false;
        }
        let new = align(mark.at + delta, 0, size[axis]);
        let changed = mark.at != new;
        mark.at = new;
        changed
    }
}

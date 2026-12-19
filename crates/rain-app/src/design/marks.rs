use rune::{Drag, Phase};

type Point = [f32; 2];
type Rect = [f32; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tool {
    #[default]
    Inspect,
    Horizontal,
    Vertical,
    Rectangle,
}

impl Tool {
    fn axis(self) -> Option<usize> {
        match self {
            Self::Horizontal => Some(1),
            Self::Vertical => Some(0),
            _ => None,
        }
    }
}

/// Manual marks use window coordinates in logical points. A drag edits a draft until release.
#[derive(Clone, Debug, Default)]
pub(super) struct Marks {
    pub(super) tool: Tool,
    pub(super) snap: bool,
    placed: Vec<Mark>,
    selected: Option<usize>,
    drag: Option<Gesture>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    /// The coordinate along the axis perpendicular to the line.
    Guide { axis: usize, at: f32 },
    /// Left, top, width and height.
    Rectangle(Rect),
}

#[derive(Clone, Copy, Debug)]
struct Gesture {
    start: Point,
    edit: Edit,
    draft: Mark,
}

#[derive(Clone, Copy, Debug)]
enum Edit {
    PlaceGuide { axis: usize },
    Guide { axis: usize, at: f32 },
    Create { anchor: Point },
    Move { rect: Rect },
    Resize { rect: Rect, edges: [Option<usize>; 2] },
}

const HIT: f32 = 5.;
const GUIDE_HIT: f32 = 3.;

fn between(a: Point, b: Point) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), (a[0] - b[0]).abs(), (a[1] - b[1]).abs()]
}

/// Round to the grid in logical points, then keep the coordinate in the window.
fn align(value: f32, grid: u8, max: f32) -> f32 {
    let step = f32::from(grid);
    let value = if grid == 0 { value } else { (value / step).round() * step };
    value.clamp(0., max.max(0.))
}

fn translate(rect: Rect, delta: Point, size: Point, grid: u8) -> Rect {
    [
        align(rect[0] + delta[0], grid, size[0] - rect[2]),
        align(rect[1] + delta[1], grid, size[1] - rect[3]),
        rect[2],
        rect[3],
    ]
}

impl Mark {
    fn hit(self, tool: Tool, p: Point, size: Point) -> Option<Edit> {
        match self {
            Self::Guide { axis, at } if tool.axis() == Some(axis) && at <= size[axis] && (p[axis] - at).abs() <= GUIDE_HIT => {
                Some(Edit::Guide { axis, at })
            }
            Self::Rectangle(rect) if tool == Tool::Rectangle => {
                let distances = [0, 1].map(|i| [p[i] - rect[i], rect[i] + rect[i + 2] - p[i]]);
                if distances.iter().flatten().any(|&d| d < -HIT) {
                    return None;
                }
                let edges = distances.map(|[a, b]| {
                    if a.abs() <= b.abs() && a.abs() <= HIT {
                        Some(0)
                    } else if b.abs() <= HIT {
                        Some(1)
                    } else {
                        None
                    }
                });
                Some(if edges == [None, None] {
                    Edit::Move { rect }
                } else {
                    Edit::Resize { rect, edges }
                })
            }
            _ => None,
        }
    }
}

impl Edit {
    fn mark(self, start: Point, p: Point, size: Point, grid: u8) -> Mark {
        let coord = |i| align(p[i], grid, size[i]);
        let delta = [p[0] - start[0], p[1] - start[1]];
        match self {
            Self::PlaceGuide { axis } => Mark::Guide { axis, at: coord(axis) },
            Self::Guide { axis, at } => Mark::Guide {
                axis,
                at: if delta[axis] == 0. {
                    at
                } else {
                    align(at + delta[axis], grid, size[axis])
                },
            },
            Self::Create { anchor } => Mark::Rectangle(between(anchor, [coord(0), coord(1)])),
            Self::Move { rect } if delta == [0., 0.] => Mark::Rectangle(rect),
            Self::Move { rect } => Mark::Rectangle(translate(rect, delta, size, grid)),
            Self::Resize { rect, edges } => {
                let mut low = [rect[0], rect[1]];
                let mut high = [rect[0] + rect[2], rect[1] + rect[3]];
                for (i, edge) in edges.into_iter().enumerate() {
                    if let Some(edge) = edge
                        && delta[i] != 0.
                    {
                        let value = if edge == 0 { &mut low[i] } else { &mut high[i] };
                        *value = align(*value + delta[i], grid, size[i]);
                    }
                }
                Mark::Rectangle(between(low, high))
            }
        }
    }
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
        Some(Mark::Guide {
            axis,
            at: align(p[axis], self.grid(grid), size[axis]),
        })
    }

    /// Yield each mark and its selection state. A drag temporarily replaces the original.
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

    /// Apply a pointer event in window points. Return whether the overlay needs repainting.
    pub(super) fn drag(&mut self, event: &Drag, size: Point, grid: u8) -> bool {
        if event.cancelled() {
            return self.cancel_drag();
        }
        let p = event.window;
        let grid = self.grid(grid);
        match event.phase {
            Phase::Down => {
                let hit = if event.press_mods.shift {
                    None
                } else {
                    self.placed
                        .iter()
                        .enumerate()
                        .rev()
                        .find_map(|(i, mark)| mark.hit(self.tool, p, size).map(|edit| (i, edit)))
                };
                self.selected = hit.map(|(i, _)| i);
                let edit = match hit {
                    Some((_, edit)) => edit,
                    None => match self.tool.axis() {
                        Some(axis) => Edit::PlaceGuide { axis },
                        None => Edit::Create {
                            anchor: [0, 1].map(|i| align(p[i], grid, size[i])),
                        },
                    },
                };
                self.drag = Some(Gesture {
                    start: p,
                    edit,
                    draft: edit.mark(p, p, size, grid),
                });
                true
            }
            Phase::Move => {
                let Some(drag) = &mut self.drag else { return false };
                let next = drag.edit.mark(drag.start, p, size, grid);
                let changed = drag.draft != next;
                drag.draft = next;
                changed
            }
            Phase::Up => {
                let Some(drag) = self.drag.take() else { return false };
                let mark = drag.edit.mark(drag.start, p, size, grid);
                if !matches!(mark, Mark::Rectangle([_, _, w, h]) if w == 0. || h == 0.) {
                    if let Some(i) = self.selected {
                        self.placed[i] = mark;
                    } else {
                        self.selected = Some(self.placed.len());
                        self.placed.push(mark);
                    }
                }
                true
            }
        }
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

    /// Move the selection by an exact number of points, independent of grid snapping.
    pub(super) fn nudge(&mut self, axis: usize, delta: f32, size: Point) -> bool {
        let Some(i) = self.selected.filter(|_| self.drag.is_none()) else {
            return false;
        };
        let old = self.placed[i];
        let new = match old {
            Mark::Guide { axis: guide, at } if axis == guide => Mark::Guide {
                axis,
                at: align(at + delta, 0, size[axis]),
            },
            Mark::Guide { .. } => return false,
            Mark::Rectangle(mut rect) => {
                rect[axis] = align(rect[axis] + delta, 0, size[axis] - rect[axis + 2]);
                Mark::Rectangle(rect)
            }
        };
        self.placed[i] = new;
        old != new
    }
}

//! Native inspector. Keep presentation reads outside the view: the desktop hook sees the
//! frame Rune actually drew, including scroll offsets and transitions. Pointer handlers
//! work on the latest snapshot even when several events arrive between frames.
mod geometry;
mod input;
mod overlay;

use std::cell::RefCell;

use rune::{El, ElementInfo, Key, MotionElement, Runtime};
use rune_kit::Kit;

use geometry::Identity;

pub(crate) trait Inspectable: 'static {
    fn design(&self) -> &Design;
    fn design_mut(&mut self) -> &mut Design;
}

impl Inspectable for crate::App {
    fn design(&self) -> &Design {
        &self.design
    }
    fn design_mut(&mut self) -> &mut Design {
        &mut self.design
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Design {
    pub(crate) enabled: bool,
    pub(crate) paused: bool,
    guides: bool,
    centers: bool,
    parents: bool,
    measure: bool,
    details: bool,
    pub(crate) grid: u8,
    pub(crate) alt: bool,
    pub(crate) point: Option<[f32; 2]>,
    pin: Option<Identity>,
    history: Vec<Identity>,
    frame: RefCell<Snapshot>,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            enabled: false,
            paused: false,
            guides: true,
            centers: false,
            parents: true,
            measure: true,
            details: false,
            grid: 0,
            alt: false,
            point: None,
            pin: None,
            history: Vec::new(),
            frame: RefCell::default(),
        }
    }
}

#[derive(Default, Clone, Debug)]
struct Snapshot {
    size: [f32; 2],
    nodes: Vec<ElementInfo>,
    motion: Vec<MotionElement>,
    hover: Option<usize>,
    point: Option<[f32; 2]>,
    // Node IDs follow paths while the text hash catches recycled anonymous rows.
    identities: Vec<(rune::NodeId, u64, u16)>,
}

impl Snapshot {
    fn at(&self, point: [f32; 2]) -> Option<usize> {
        if self.point == Some(point) {
            self.hover
        } else {
            geometry::pick(&self.nodes, point, |_| true)
        }
    }

    // Use the allocation-free motion stream for ordinary pointer movement and scrolling.
    // The overlay is always the last child. Its labels changing must never dirty our cache.
    fn refresh<S: Inspectable>(&mut self, rt: &Runtime<S>) {
        rt.motion_elements(&mut self.motion);
        let end = self
            .motion
            .iter()
            .position(|m| m.parent == Some(0) && rt.element_path(m.id).is_some_and(|(_, key)| key == Some("rain-design")))
            .unwrap_or(self.motion.len());
        self.motion.truncate(end);
        let signature = |m: &MotionElement| {
            (
                m.id,
                m.text_hash,
                m.flags & (MotionElement::EXITING | MotionElement::VIRTUAL | MotionElement::PAINTS),
            )
        };
        let changed = self.identities.iter().copied().ne(self.motion.iter().map(signature));
        if changed {
            self.nodes = rt.elements();
            self.nodes.truncate(end);
            self.identities.clear();
            self.identities.extend(self.motion.iter().map(signature));
        }
        for (n, m) in self.nodes.iter_mut().zip(&self.motion) {
            n.rect = m.rect;
            n.visible = m.visible;
            n.opacity = m.opacity;
            n.scale = m.scale;
        }
    }
}

impl Design {
    fn report(&self) -> Option<String> {
        use std::fmt::Write;
        let f = self.frame.borrow();
        let (selected, other) = self.selection(&f);
        let n = &f.nodes[selected?];
        let [x, y, w, h] = n.rect;
        let mut text = format!("{} ({}) · {w} × {h} pt at ({x}, {y})", n.path, n.role);
        if let Some(j) = other {
            let b = &f.nodes[j];
            let [dx, dy] = geometry::gap(n.rect, b.rect);
            let [horizontal, vertical] = geometry::offsets(n.rect, b.rect);
            let _ = write!(
                text,
                "\nTo {} · X/Y gaps (negative = overlap) {dx}, {dy} pt · L/C/R {horizontal:?} · T/C/B {vertical:?}",
                b.path
            );
        } else if let Some(p) = n.parent {
            let dist = geometry::edges(n.rect, f.nodes[p].rect);
            let _ = write!(text, "\nParent {} · L/T/R/B {dist:?} pt", f.nodes[p].path);
        }
        if self.details {
            overlay::style_fields(n, |label, value| {
                let _ = write!(text, "\n{label} {value}");
            });
        }
        Some(text)
    }

    fn select(&mut self, point: [f32; 2]) {
        self.point = Some(point);
        let f = self.frame.get_mut();
        self.pin = f.at(point).map(|i| Identity::new(&f.nodes, i));
        self.history.clear();
    }

    fn navigate(&mut self, key: &Key) {
        let f = self.frame.get_mut();
        let current = match &self.pin {
            Some(id) => id.resolve(&f.nodes),
            None => self.point.and_then(|p| f.at(p)),
        };
        if let Some(i) = current.and_then(|i| geometry::navigate(&f.nodes, i, key, &mut self.history)) {
            self.pin = Some(Identity::new(&f.nodes, i));
        }
    }

    fn selection(&self, f: &Snapshot) -> (Option<usize>, Option<usize>) {
        let hover = || self.point.and_then(|p| f.at(p));
        match &self.pin {
            None => (hover(), None),
            Some(id) => {
                let pin = id.resolve(&f.nodes);
                (pin, if self.alt { hover().filter(|i| Some(*i) != pin) } else { None })
            }
        }
    }
}

pub(crate) fn attach<S: Inspectable>(s: &S, root: El, scale: f32, k: &Kit) -> El {
    let d = s.design();
    if !d.enabled {
        return root;
    }
    let f = d.frame.borrow();
    let (selected, compare) = d.selection(&f);
    let content = overlay::draw(d, &f.nodes, selected, compare, f.size, scale, k);
    root.child(if d.paused {
        content.key("rain-design-paused")
    } else {
        d.shield::<S>(content)
    })
}

pub(crate) fn watch<S: Inspectable>(app: rune::App<S>) -> rune::App<S> {
    let handle = app.handle();
    app.modifier_keys().on_frame_drawn(move |rt| {
        if observe(rt) {
            handle.update_if(|s, _| reconcile(s.design_mut()));
        }
    })
}

pub(crate) fn reconcile(d: &mut Design) -> bool {
    if !d.enabled {
        return false;
    }
    d.point = d.frame.get_mut().point;
    if d.pin.as_ref().is_some_and(|id| id.resolve(&d.frame.get_mut().nodes).is_none()) {
        d.pin = None;
        d.history.clear();
    }
    true
}

/// Ask for a follow-up view only if the overlay's inputs changed after presentation.
pub(crate) fn observe<S: Inspectable>(rt: &Runtime<S>) -> bool {
    let d = rt.state.design();
    if !d.enabled {
        return false;
    }
    let mut f = d.frame.borrow_mut();
    let size = [rt.viewport.0, rt.viewport.1];
    let resized = size != f.size;
    f.size = size;
    if d.paused {
        f.identities.clear();
        f.point = rt.pointer().map(|(x, y)| [x, y]);
        return resized;
    }
    let measured = |f: &Snapshot| {
        let (a, b) = d.selection(f);
        [a, b, a.and_then(|i| f.nodes[i].parent)].map(|index| {
            index.map(|i| {
                let n = &f.nodes[i];
                (
                    f.identities.get(i).copied(),
                    n.rect,
                    n.visible,
                    n.opacity,
                    n.radius,
                    n.fill,
                    n.text_color,
                    d.details.then(|| {
                        (
                            n.text_style.clone(),
                            n.layout,
                            n.padding,
                            n.margin,
                            n.border_widths,
                            n.border_color,
                            n.effective_fill,
                            n.help.clone(),
                            n.trace_name,
                        )
                    }),
                )
            })
        })
    };
    let before = measured(&f);
    f.refresh(rt);
    f.point = rt.pointer().map(|(x, y)| [x, y]);
    f.hover = f
        .point
        .and_then(|p| geometry::pick(&f.nodes, p, |key| rt.contains(key, p[0], p[1])));
    // Style and help can change without a geometry or identity change. Only read
    // metadata for the element whose details are displayed.
    if d.details
        && let Some(i) = d.selection(&f).0
        && let Some(node) = rt.element_info(f.motion[i].id)
    {
        f.nodes[i] = node;
    }
    resized || d.point != f.point || before != measured(&f) || (d.pin.is_some() && d.selection(&f).0.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_details_follow_changes_at_a_stable_path_and_settle() {
        struct Fixture {
            design: Design,
            padding: f32,
            help: &'static str,
        }
        impl Inspectable for Fixture {
            fn design(&self) -> &Design {
                &self.design
            }
            fn design_mut(&mut self) -> &mut Design {
                &mut self.design
            }
        }
        let state = Fixture {
            design: Design {
                enabled: true,
                details: true,
                ..Design::default()
            },
            padding: 2.,
            help: "Before",
        };
        let mut rt = Runtime::new(
            state,
            |s, _| rune::el().key("sample").size(100., 80.).padding(s.padding).help(s.help),
            (100., 80.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_move(30., 30.);
        rt.frame(0.);
        assert!(observe(&rt));
        reconcile(&mut rt.state.design);
        assert!(!observe(&rt));
        rt.update(|s, tx| {
            tx.instant();
            s.padding = 5.;
        });
        rt.frame(0.);
        assert!(observe(&rt));
        assert!(rt.state.design.report().unwrap().contains("Padding LTRB 5  5  5  5 pt"));
        rt.update(|s, tx| {
            tx.instant();
            s.help = "After";
        });
        rt.frame(0.);
        assert!(observe(&rt));
        assert!(!observe(&rt));
    }
}

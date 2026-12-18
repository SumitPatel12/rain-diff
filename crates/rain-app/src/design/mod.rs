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
    spare: Vec<ElementInfo>,
    motion: Vec<MotionElement>,
    previous: Vec<MotionElement>,
    quiet: Option<(u64, u64)>,
    hover: Option<usize>,
    point: Option<[f32; 2]>,
    ids: Vec<rune::NodeId>,
}

impl Snapshot {
    // Keep only the target and the four ancestors used by the breadcrumb.
    fn insert<S: Inspectable>(&mut self, rt: &Runtime<S>, i: usize, mut node: ElementInfo, depth: usize) -> usize {
        let m = self.motion[i];
        if let Some(slot) = self.ids.iter().position(|id| *id == m.id) {
            return slot;
        }
        node.parent = m.parent.filter(|_| depth < 4).and_then(|p| {
            let p = p as usize;
            let parent = self.motion[p];
            if let Some(slot) = self.ids.iter().position(|id| *id == parent.id) {
                return Some(slot);
            }
            let info = rt.motion_design_info(&parent, self.spare.pop())?;
            Some(self.insert(rt, p, info, depth + 1))
        });
        self.ids.push(m.id);
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    fn hit<S: Inspectable>(&mut self, rt: &Runtime<S>, [x, y]: [f32; 2]) -> Option<usize> {
        for i in (0..self.motion.len()).rev() {
            let m = self.motion[i];
            let [l, t, w, h] = m.visible;
            if x < l
                || x >= l + w
                || y < t
                || y >= t + h
                || m.opacity <= 0.
                || m.is(MotionElement::EXITING | MotionElement::VIRTUAL | MotionElement::SECURE)
            {
                continue;
            }
            if let Some(slot) = self.ids.iter().position(|id| *id == m.id) {
                if geometry::hit(&self.nodes[slot], |key| rt.contains(key, x, y)) {
                    return Some(slot);
                }
                continue;
            }
            let Some(n) = rt.motion_design_info(&m, self.spare.pop()) else {
                continue;
            };
            if geometry::hit(&n, |key| rt.contains(key, x, y)) {
                return Some(self.insert(rt, i, n, 0));
            }
            self.spare.push(n);
        }
        None
    }

    fn refresh<S: Inspectable>(&mut self, rt: &Runtime<S>, d: &Design) {
        let pin = d.pin.as_ref().and_then(|id| id.resolve(&self.nodes)).map(|i| self.ids[i]);
        let quiet = (!rt.animating()).then(|| (rune::commit_generation(), rt.live_only_events()));
        let point = rt.pointer().map(|(x, y)| [x, y]);
        let reuse = quiet.is_some() && self.quiet == quiet && self.point == point && (d.pin.is_none() || pin.is_some());
        self.quiet = quiet;
        if reuse {
            std::mem::swap(&mut self.motion, &mut self.previous);
        }
        rt.motion_elements(&mut self.motion);
        if let Some(end) = self
            .motion
            .iter()
            .position(|m| m.parent == Some(0) && rt.element_path(m.id).is_some_and(|(_, key)| key == Some("rain-design")))
        {
            self.motion.truncate(end);
        }
        if reuse
            && self.motion.len() == self.previous.len()
            && self.motion.iter().zip(&self.previous).all(|(a, b)| {
                a.id == b.id
                    && a.parent == b.parent
                    && a.flags == b.flags
                    && a.text_hash == b.text_hash
                    && a.rect == b.rect
                    && a.visible == b.visible
                    && a.opacity == b.opacity
                    && a.scale == b.scale
            })
        {
            return;
        }
        // Recycle strings in the same order that we request details (leaf first).
        // Parents precede children. Put the pin branch last so pop() visits it first.
        std::mem::swap(&mut self.nodes, &mut self.spare);
        if let Some(i) = pin.and_then(|id| self.ids.iter().position(|old| *old == id)) {
            self.spare.rotate_left(i + 1);
        }
        self.ids.clear();
        self.point = point;
        if let Some(identity) = &d.pin
            && let Some(i) = self.motion.iter().position(|m| {
                !m.is(MotionElement::SECURE)
                    && match pin {
                        Some(id) => m.id == id,
                        None => rt.element_path(m.id).is_some_and(|(path, _)| path == identity.path),
                    }
            })
            && let Some(node) = rt.motion_design_info(&self.motion[i], self.spare.pop())
        {
            self.insert(rt, i, node, 0);
        }
        self.hover = self.point.and_then(|point| self.hit(rt, point));
        self.spare.clear();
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
            let _ = write!(
                text,
                "\nVisible {:?}\nRadius {} pt\nOpacity {}%",
                n.visible,
                n.radius,
                n.opacity * 100.
            );
            if let Some(trace) = n.trace_name {
                let _ = write!(text, "\nTrace {trace}");
            }
            if let Some(help) = &n.help {
                let _ = write!(text, "\nTooltip {help}");
            }
            overlay::style_fields(n, |label, value| {
                let _ = write!(text, "\n{label} {}", value());
            });
        }
        Some(text)
    }

    fn select(&mut self, point: [f32; 2]) {
        self.point = Some(point);
        let f = self.frame.get_mut();
        self.pin = f.hover.map(|i| Identity::new(&f.nodes, i));
        self.history.clear();
    }

    fn select_from_tree(&mut self, nodes: &[ElementInfo], key: Option<&Key>) {
        if !self.enabled || self.paused {
            return;
        }
        let f = self.frame.get_mut();
        let end = nodes
            .iter()
            .position(|n| n.key.as_deref() == Some("rain-design") && n.parent == Some(0))
            .unwrap_or(nodes.len());
        let nodes = &nodes[..end];
        let pick = || self.point.and_then(|p| geometry::pick(nodes, p, |_| true));
        let index = if let Some(key) = key {
            let current = match &self.pin {
                Some(id) => id.resolve(nodes),
                None => f.hover.and_then(|i| Identity::new(&f.nodes, i).resolve(nodes)).or_else(pick),
            };
            let Some(next) = current.and_then(|i| geometry::navigate(nodes, i, key, &mut self.history)) else {
                return;
            };
            Some(next)
        } else {
            self.history.clear();
            pick()
        };
        self.pin = index.map(|i| Identity::new(nodes, i));
    }

    fn selection(&self, f: &Snapshot) -> (Option<usize>, Option<usize>) {
        let hover = f.hover;
        match &self.pin {
            None => (hover, None),
            Some(id) => {
                let pin = id.resolve(&f.nodes);
                (pin, if self.alt { hover.filter(|i| Some(*i) != pin) } else { None })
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
        f.quiet = None;
        f.point = rt.pointer().map(|(x, y)| [x, y]);
        return resized;
    }
    if resized {
        f.quiet = None;
    }
    let measured = |f: &Snapshot| {
        let (a, b) = d.selection(f);
        [a, b, a.and_then(|i| f.nodes[i].parent)].map(|index| {
            index.map(|i| {
                let n = &f.nodes[i];
                (
                    f.ids[i],
                    (n.role, n.trace_name),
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
                        )
                    }),
                )
            })
        })
    };
    let before = measured(&f);
    f.refresh(rt, d);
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
    impl Inspectable for Design {
        fn design(&self) -> &Design {
            self
        }
        fn design_mut(&mut self) -> &mut Design {
            self
        }
    }

    #[test]
    fn pin_rejects_same_length_replacement_outside_motion_hash() {
        struct Sample {
            design: Design,
            ch: char,
        }
        impl Inspectable for Sample {
            fn design(&self) -> &Design {
                &self.design
            }
            fn design_mut(&mut self) -> &mut Design {
                &mut self.design
            }
        }
        let state = Sample {
            design: Design {
                enabled: true,
                ..Default::default()
            },
            ch: 'a',
        };
        let mut rt = Runtime::new(
            state,
            |s, _| {
                rune::text(format!("{}{}{}", "a".repeat(80), s.ch, "z".repeat(80)))
                    .key("sample")
                    .size(100., 80.)
            },
            (100., 80.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_move(30., 30.);
        rt.frame(0.);
        observe(&rt);
        reconcile(&mut rt.state.design);
        rt.state.design.select([30., 30.]);
        assert!(rt.state.design.pin.is_some());
        rt.update(|s, tx| {
            tx.instant();
            s.ch = 'b';
        });
        rt.frame(0.);
        let changed = observe(&rt);
        reconcile(&mut rt.state.design);
        assert!(changed);
        assert!(rt.state.design.pin.is_none());
        let f = rt.state.design.frame.borrow();
        assert_eq!(f.nodes[f.hover.unwrap()].text.as_ref().unwrap().as_bytes()[80], b'b');
    }

    #[test]
    fn secure_descendants_are_excluded_from_the_inspector_and_copy() {
        let mut rt = Runtime::new(
            Design {
                enabled: true,
                details: true,
                ..Design::default()
            },
            |_, _| {
                rune::col().key("root").size(120., 90.).child(
                    rune::col()
                        .secure()
                        .key("private")
                        .size(120., 90.)
                        .child(rune::text("secret").key("sensitive-key").help("sensitive-help")),
                )
            },
            (120., 90.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_move(7., 7.);
        rt.frame(0.);
        assert!(observe(&rt));
        reconcile(&mut rt.state);
        let report = rt.state.report().unwrap();
        assert!(report.contains("root"));
        assert!(!report.contains("private") && !report.contains("sensitive") && !report.contains("secret"));
    }
}

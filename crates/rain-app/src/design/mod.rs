mod geometry;
mod input;
mod marks;
mod overlay;

use std::cell::RefCell;

use rune::{El, ElementInfo, Key, MotionElement, Runtime};
use rune_kit::Kit;

use geometry::Identity;
use marks::{Marks, Tool};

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
    marks: Marks,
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
            marks: Marks::default(),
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
    at: Vec<u32>,
    scale: f32,
    backdrop: Option<rune::Color>,
    backed: (bool, Option<rune::NodeId>),
}

impl Snapshot {
    fn context(&self) -> overlay::Context {
        overlay::Context {
            backdrop: self.backdrop,
            scale: self.scale,
        }
    }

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
        self.at.push(i as u32);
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

    fn backdrop<S: Inspectable>(&mut self, rt: &Runtime<S>, slot: usize) -> Option<rune::Color> {
        fn add(acc: &mut [f32; 4], c: rune::Color) -> bool {
            let k = (1. - acc[3]) * c.a;
            *acc = [acc[0] + k * c.r, acc[1] + k * c.g, acc[2] + k * c.b, acc[3] + k];
            acc[3] >= 0.999
        }
        self.nodes[slot].text_color?;
        let mut acc = [0.; 4];
        let mut m = self.motion[self.at[slot] as usize];
        let mut fill = self.nodes[slot].effective_fill;
        loop {
            if let Some(c) = fill
                && add(&mut acc, c)
            {
                return Some(rune::Color {
                    r: acc[0],
                    g: acc[1],
                    b: acc[2],
                    a: 1.,
                });
            }
            loop {
                m = self.motion[m.parent? as usize];
                if m.is(MotionElement::PAINTS) {
                    break;
                }
            }
            fill = match self.ids.iter().position(|id| *id == m.id) {
                Some(known) => self.nodes[known].effective_fill,
                None => {
                    let info = rt.motion_design_info(&m, self.spare.pop())?;
                    let fill = info.effective_fill;
                    self.spare.push(info);
                    fill
                }
            };
        }
    }

    fn refresh<S: Inspectable>(&mut self, rt: &Runtime<S>, d: &Design) {
        let pin = d.pin.as_ref().and_then(|id| id.resolve(&self.nodes)).map(|i| self.ids[i]);
        let quiet = (!rt.animating()).then(|| (rune::commit_generation(), rt.live_only_events()));
        let point = rt.pointer().map(|(x, y)| [x, y]);
        let primary = if d.pin.is_some() { pin } else { self.hover.map(|i| self.ids[i]) };
        let reuse = quiet.is_some()
            && self.quiet == quiet
            && self.point == point
            && (d.pin.is_none() || pin.is_some())
            && self.backed == (d.details, primary);
        self.quiet = quiet;
        if reuse {
            std::mem::swap(&mut self.motion, &mut self.previous);
        }
        rt.motion_elements(&mut self.motion);
        if let Some(end) = self
            .motion
            .iter()
            .rposition(|m| m.parent == Some(0) && rt.element_path(m.id).is_some_and(|(_, key)| key == Some("rain-design")))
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
        // Recycle strings in request order: leaf first, and the pin's branch last so pop() meets it first.
        std::mem::swap(&mut self.nodes, &mut self.spare);
        if let Some(i) = pin.and_then(|id| self.ids.iter().position(|old| *old == id)) {
            self.spare.rotate_left(i + 1);
        }
        self.ids.clear();
        self.at.clear();
        self.point = point;
        let mut pinned = None;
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
            pinned = Some(self.insert(rt, i, node, 0));
        }
        self.hover = self.point.and_then(|point| self.hit(rt, point));
        let primary = if d.pin.is_some() { pinned } else { self.hover };
        self.backdrop = primary.filter(|_| d.details).and_then(|slot| self.backdrop(rt, slot));
        self.backed = (d.details, primary.map(|slot| self.ids[slot]));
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
            overlay::style_fields(n, f.context(), |label, value| {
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
        if !self.enabled || self.paused || self.marks.tool != Tool::Inspect {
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
    let (selected, compare) = if d.paused || d.marks.tool != Tool::Inspect {
        (None, None)
    } else {
        d.selection(&f)
    };
    let cx = overlay::Context {
        backdrop: f.backdrop,
        scale,
    };
    let content = overlay::draw(d, &f.nodes, selected, compare, f.size, cx, k);
    root.child(if d.paused {
        content.key("rain-design-paused")
    } else {
        d.shield::<S>(content)
    })
}

pub(crate) fn watch<S: Inspectable>(app: rune::App<S>) -> rune::App<S> {
    let handle = app.handle();
    app.modifier_keys()
        .on_focus(|s: &mut S, focused, _| {
            if !focused {
                s.design_mut().alt = false;
            }
        })
        .on_frame_drawn(move |rt| {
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
    if d.paused || d.marks.tool != Tool::Inspect {
        return true;
    }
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
    f.scale = rt.env().scale;
    if d.paused || d.marks.tool != Tool::Inspect {
        f.quiet = None;
        f.point = rt.pointer().map(|(x, y)| [x, y]);
        return resized || (!d.paused && d.marks.guide_preview(d.point, size, d.grid) != d.marks.guide_preview(f.point, size, d.grid));
    }
    if resized {
        f.quiet = None;
    }
    let measured = |f: &Snapshot| {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        let (a, b) = d.selection(f);
        for index in [a, b, a.and_then(|i| f.nodes[i].parent)] {
            let Some(i) = index else {
                h.write_u8(0);
                continue;
            };
            let n = &f.nodes[i];
            f.ids[i].hash(&mut h);
            n.role.hash(&mut h);
            n.trace_name.hash(&mut h);
            let colour = |c: rune::Color| [c.r, c.g, c.b, c.a].map(f32::to_bits);
            let floats = |h: &mut std::hash::DefaultHasher, v: &[f32]| v.iter().for_each(|x| h.write_u32(x.to_bits()));
            floats(&mut h, &n.rect);
            floats(&mut h, &n.visible);
            floats(&mut h, &[n.opacity, n.radius]);
            colour(n.fill).hash(&mut h);
            n.text_color.map(colour).hash(&mut h);
            if d.details {
                floats(&mut h, &n.padding);
                floats(&mut h, &n.margin);
                floats(&mut h, &n.border_widths);
                n.border_color.map(colour).hash(&mut h);
                n.effective_fill.map(colour).hash(&mut h);
                n.help.hash(&mut h);
                if let Some(t) = &n.text_style {
                    t.family.hash(&mut h);
                    t.italic.hash(&mut h);
                    [t.size, t.weight, t.line_height, t.tracking].map(f32::to_bits).hash(&mut h);
                }
                if let Some(l) = n.layout {
                    [l.gap[0], l.gap[1], l.grow, l.shrink].map(f32::to_bits).hash(&mut h);
                    (l.direction, l.wrap, l.align, l.justify, l.align_self).hash(&mut h);
                }
                (n.text_style.is_some(), n.layout.is_some()).hash(&mut h);
            }
        }
        if d.details {
            f.backdrop.map(|c| [c.r, c.g, c.b].map(f32::to_bits)).hash(&mut h);
        }
        h.finish()
    };
    let before = measured(&f);
    f.refresh(rt, d);
    resized || d.point != f.point || before != measured(&f) || (d.pin.is_some() && d.selection(&f).0.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_observer_only_repaints_for_preview_or_viewport_changes() {
        let mut design = Design {
            enabled: true,
            grid: 8,
            ..Design::default()
        };
        design.marks.set_tool(Tool::Horizontal);
        design.marks.snap = true;
        let mut rt = Runtime::new(
            design,
            |_, _| rune::el().key("sample").size(200., 160.),
            (200., 160.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        assert!(observe(&rt));
        reconcile(&mut rt.state);
        rt.pointer_move(20., 50.);
        rt.frame(0.);
        assert!(observe(&rt));
        reconcile(&mut rt.state);
        rt.pointer_move(120., 49.);
        for _ in 0..60 {
            rt.frame(0.);
            assert!(!observe(&rt));
        }
        let frame = rt.state.frame.borrow();
        assert!(frame.motion.is_empty() && frame.nodes.is_empty());
    }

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
    fn contrast_reads_through_unpainted_wrappers_to_the_first_opaque_fill() {
        let mut rt = Runtime::new(
            Design {
                enabled: true,
                details: true,
                ..Design::default()
            },
            |_, _| {
                let white = rune::Color::WHITE;
                let mut label = rune::text("Label").key("label").color(white.alpha(0.5));
                for _ in 0..6 {
                    label = rune::col().child(label);
                }
                rune::col()
                    .key("root")
                    .size(200., 90.)
                    .fill(rune::Color::BLACK)
                    .child(rune::col().key("tint").size(200., 90.).fill(white.alpha(0.5)).child(label))
            },
            (200., 90.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.pointer_move(4., 4.);
        rt.frame(0.);
        assert!(observe(&rt));
        reconcile(&mut rt.state);
        let report = rt.state.report().unwrap();
        assert!(report.starts_with("root/tint/"), "{report}");
        let expected = (0.75_f64 + 0.05) / (0.5 + 0.05);
        assert!(
            report.contains(&format!("Contrast {:.2} : 1  below AA", (expected * 100.).floor() / 100.)),
            "{report}"
        );
        assert!(!observe(&rt));
        rt.state.details = false;
        assert!(observe(&rt) || rt.state.frame.borrow().backdrop.is_none());
        assert!(rt.state.frame.borrow().backdrop.is_none());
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

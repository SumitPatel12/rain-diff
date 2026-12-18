//! Presented rectangles are [x, y, width, height] in window points. Only picking uses the
//! clipped rectangle. Measuring it instead would, for example, hide overflow on a scrolled row.
use rune::{ElementInfo, Key};

type Rect = [f32; 4];

/// Left, top, right, bottom. A negative distance is an overhang.
pub(super) fn edges(child: Rect, parent: Rect) -> Rect {
    let [x, y, w, h] = child;
    let [px, py, pw, ph] = parent;
    [x - px, y - py, (px + pw) - (x + w), (py + ph) - (y + h)]
}

/// The space between the two projections on each axis, or minus the length they share.
pub(super) fn gap(a: Rect, b: Rect) -> [f32; 2] {
    [0, 1].map(|i| a[i].max(b[i]) - (a[i] + a[i + 2]).min(b[i] + b[i + 2]))
}

/// Start, centre and end offsets of B from A, first across, then down.
pub(super) fn offsets(a: Rect, b: Rect) -> [[f32; 3]; 2] {
    [0, 1].map(|i| [0.0, 0.5, 1.0].map(|f| (b[i] + f * b[i + 2]) - (a[i] + f * a[i + 2])))
}

fn available(nodes: &[ElementInfo], i: usize) -> bool {
    let n = &nodes[i];
    !n.exiting
        && !n.virtual_extent
        && n.opacity > 0.0
        && n.visible[2] > 0.0
        && n.visible[3] > 0.0
        && !std::iter::successors(Some(i), |&j| nodes[j].parent).any(|j| nodes[j].key.as_deref() == Some("rain-design"))
}

/// Rain appends popovers after their contents. Walk backwards, letting empty layout boxes
/// pass through to painted content. They remain reachable by navigating the hierarchy.
pub(super) fn pick(nodes: &[ElementInfo], [x, y]: [f32; 2], contains: impl Fn(&str) -> bool) -> Option<usize> {
    (0..nodes.len()).rev().find(|&i| {
        let n = &nodes[i];
        let [l, t, w, h] = n.visible;
        if x < l || x >= l + w || y < t || y >= t + h || !available(nodes, i) {
            return false;
        }
        if n.role == "group" && n.fill.a == 0.0 && n.text_color.is_none() && !n.focusable && n.key.is_none() && n.label.is_none() {
            return false;
        }
        // Runtime::contains tests the inverse transform and clip. Its selectors address keyed
        // nodes only, with the anonymous (#index) steps omitted even in a fully scoped path.
        if n.key.is_none() || n.path.starts_with("flight-source/") {
            return true;
        }
        if !n.path.contains('#') {
            return contains(&n.path);
        }
        let selector = n.path.split('/').filter(|s| !s.starts_with('#')).collect::<Vec<_>>().join("/");
        contains(&selector)
    })
}

/// Tree indices can move between frames. A recycled row can also give different content the
/// very same position, so check the semantic identity as well as the scoped key.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Identity {
    path: String,
    role: &'static str,
    label: Option<String>,
    text: Option<String>,
}

impl Identity {
    pub(super) fn new(nodes: &[ElementInfo], i: usize) -> Self {
        let n = &nodes[i];
        Self {
            path: n.path.clone(),
            role: n.role,
            label: n.label.clone(),
            text: n.text.clone(),
        }
    }

    pub(super) fn resolve(&self, nodes: &[ElementInfo]) -> Option<usize> {
        nodes.iter().enumerate().position(|(i, n)| {
            n.path == self.path && n.role == self.role && n.label == self.label && n.text == self.text && available(nodes, i)
        })
    }
}

pub(super) fn navigate(nodes: &[ElementInfo], i: usize, key: &Key, history: &mut Vec<Identity>) -> Option<usize> {
    let parent = nodes.get(i)?.parent;
    // A virtual list puts an invisible estimated extent between its rows and viewport.
    let ancestor = |j: usize| std::iter::successors(nodes[j].parent, |&p| nodes[p].parent).find(|&p| available(nodes, p));
    let sibling = |&j: &usize| nodes[j].parent == parent && available(nodes, j);
    match key {
        Key::Up => {
            let p = ancestor(i)?;
            history.push(Identity::new(nodes, i));
            Some(p)
        }
        Key::Down => history.pop()?.resolve(nodes).filter(|&j| ancestor(j) == Some(i)),
        Key::Left | Key::Right => {
            let next = if *key == Key::Left {
                (0..i).rev().find(sibling)
            } else {
                (i + 1..nodes.len()).find(sibling)
            }?;
            history.clear();
            Some(next)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime, el};

    #[test]
    fn observed_distances_keep_fractions_and_overhang() {
        let parent = [10.0, 5.5, 32.0, 24.0];
        assert_eq!(edges(parent, parent), [0.0; 4]);
        assert_eq!(edges([8.25, 9.0, 30.0, 21.0], parent), [-1.75, 3.5, 3.75, -0.5]);
    }

    #[test]
    fn projections_handle_disjoint_touching_overlapping_and_nested_boxes() {
        let a = [1.0, 3.0, 10.0, 8.0];
        for (b, distance) in [
            ([13.25, 16.0, 8.0, 9.0], [2.25, 5.0]),
            ([11.0, 1.0, 8.0, 2.0], [0.0, 0.0]),
            ([10.0, 8.0, 8.0, 9.0], [-1.0, -3.0]),
            ([2.5, 4.0, 2.0, 1.0], [-2.0, -1.0]),
        ] {
            assert_eq!(gap(a, b), distance);
            assert_eq!(gap(b, a), distance);
        }
        assert_eq!(offsets(a, [3.0, 3.0, 6.0, 8.5]), [[2.0, 0.0, -2.0], [0.0, 0.25, 0.5]]);
    }

    #[test]
    fn pick_through_inspector_and_wrappers_with_real_clipping() {
        let mut rt = Runtime::new(
            (),
            |_, _| {
                el().key("app")
                    .w_full()
                    .h_full()
                    .child(
                        el().absolute(0.0, 0.0)
                            .w(20.0)
                            .h(20.0)
                            .clip_rounded(0.0)
                            .child(el().key("target").absolute(5.0, 5.0).w(30.0).h(30.0)),
                    )
                    .child(el().absolute(0.0, 0.0).w_full().h_full())
                    .child(
                        el().key("rain-design")
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h_full()
                            .child(el().key("panel").w_full().h_full()),
                    )
            },
            (100.0, 100.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let nodes = rt.elements();
        let at = |x| pick(&nodes, [x, 10.0], |k| rt.contains(k, x, 10.0)).map(|i| nodes[i].key.as_deref().unwrap());
        assert_eq!(at(10.0), Some("target"));
        assert_eq!(at(24.0), Some("app"));
        assert_eq!(at(101.0), None);
    }

    fn node(key: &str, parent: Option<usize>) -> ElementInfo {
        ElementInfo {
            parent,
            visible: [0.0, 0.0, 12.0, 12.0],
            ..ElementInfo::stub(key)
        }
    }

    #[test]
    fn navigation_skips_hidden_and_inspector_siblings_and_restores_child() {
        let mut nodes = [
            node("root", None),
            node("row", Some(0)),
            node("a", Some(1)),
            node("b", Some(1)),
            node("c", Some(1)),
            node("rain-design", Some(0)),
        ];
        nodes[3].opacity = 0.0;
        let mut history = vec![];
        assert_eq!(navigate(&nodes, 2, &Key::Right, &mut history), Some(4));
        assert_eq!(navigate(&nodes, 4, &Key::Left, &mut history), Some(2));
        assert_eq!(navigate(&nodes, 2, &Key::Up, &mut history), Some(1));
        assert_eq!(navigate(&nodes, 1, &Key::Right, &mut history), None);
        assert_eq!(navigate(&nodes, 1, &Key::Down, &mut history), Some(2));
        assert_eq!(pick(&nodes, [1.0, 1.0], |k| k != "c"), Some(2));
    }

    #[test]
    fn navigation_crosses_the_virtual_extent_in_both_directions() {
        let mut nodes = [node("viewport", None), node("extent", Some(0)), node("row", Some(1))];
        nodes[1].virtual_extent = true;
        let mut history = vec![];
        assert_eq!(navigate(&nodes, 2, &Key::Up, &mut history), Some(0));
        assert_eq!(navigate(&nodes, 0, &Key::Down, &mut history), Some(2));
    }

    #[test]
    fn pins_follow_layout_but_not_recycled_rows() {
        let mut nodes = vec![node("row", None)];
        let pin = Identity::new(&nodes, 0);
        nodes.insert(0, node("other", None));
        nodes[1].visible[0] += 2.0;
        assert_eq!(pin.resolve(&nodes), Some(1));
        nodes[1].exiting = true;
        assert_eq!(pin.resolve(&nodes), None);
        nodes[1].exiting = false;
        nodes[1].text = Some("replacement".into());
        assert_eq!(pin.resolve(&nodes), None);
        nodes.pop();
        assert_eq!(pin.resolve(&nodes), None);
    }
}

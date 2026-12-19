mod manual;
mod panel;

use rune::{Color, El, ElementInfo, LineCap, Shape, canvas, el, row, text};
use rune_kit::Kit;

use super::Design;
use super::geometry::{edges, gap, offsets};
use crate::theme::TYPE;

type Rect = [f32; 4];

fn ink(hex: &str) -> Color {
    rune::color::hex(hex).expect("inspector colour")
}

const BLUE: &str = "#3198ff";
const VIOLET: &str = "#ac78ff";
const GREEN: &str = "#32d69b";
const ORANGE: &str = "#ff983a";
const RED: &str = "#ff525e";
const DARK: &str = "#151b28";
const MUTED: &str = "#bcc9db";

fn num(value: f32) -> String {
    if value == 0. {
        return "0".into();
    }
    if value.fract() == 0. || value.abs() < 0.001 {
        return value.to_string();
    }
    let mut label = format!("{value:.3}");
    let len = label.trim_end_matches('0').trim_end_matches('.').len();
    label.truncate(len);
    label
}

#[derive(Clone, Copy)]
pub(super) struct Context {
    pub(super) backdrop: Option<Color>,
    pub(super) scale: f32,
}

pub(super) fn contrast(text: Color, backdrop: Color) -> f64 {
    let alpha = f64::from(text.a);
    let luminance = |[r, g, b]: [f64; 3]| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let under = [backdrop.r, backdrop.g, backdrop.b].map(f64::from);
    let over = [text.r, text.g, text.b].map(f64::from);
    let (a, b) = (
        luminance([0, 1, 2].map(|i| over[i] * alpha + under[i] * (1. - alpha))),
        luminance(under),
    );
    (a.max(b) + 0.05) / (a.min(b) + 0.05) + 1e-9
}

fn off_pixel(n: &ElementInfo, scale: f32) -> impl Iterator<Item = (&'static str, f32)> {
    let [x, y, w, h] = n.rect;
    let boxed = scale > 0. && (n.fill.a > 0. || n.border_width > 0.);
    [("L", x), ("T", y), ("R", x + w), ("B", y + h)]
        .into_iter()
        .filter(move |_| boxed)
        .map(move |(side, v)| (side, v * scale - (v * scale).round()))
        .filter(|(_, off)| off.abs() > 0.01)
}

pub(super) fn style_fields(n: &ElementInfo, cx: Context, mut add: impl FnMut(&'static str, &dyn Fn() -> String)) {
    if off_pixel(n, cx.scale).next().is_some() {
        add("Off pixel", &|| {
            let sides = off_pixel(n, cx.scale)
                .map(|(side, off)| format!("{side} {}", num(off)))
                .collect::<Vec<_>>();
            format!("{} px", sides.join("  "))
        });
    }
    if let Some(t) = &n.text_style {
        let family = t.family.as_deref().unwrap_or("Unknown");
        add("Font", &|| {
            format!("{family}  {}{}", num(t.weight), if t.italic { " italic" } else { "" })
        });
        add("Size / line", &|| format!("{} / {} pt", num(t.size), num(t.line_height)));
        add("Tracking", &|| format!("{} pt", num(t.tracking)));
    }
    let sides = |values: [f32; 4]| format!("{} pt", values.map(num).join("  "));
    add("Padding LTRB", &|| sides(n.padding));
    add("Margin LTRB", &|| sides(n.margin));
    if n.border_width > 0. {
        add("Border LTRB", &|| sides(n.border_widths));
        if let Some(c) = n.border_color {
            add("Border colour", &|| c.hex());
        }
    }
    if let Some(layout) = n.layout {
        add("Flex", &|| format!("{:?}  {:?}", layout.direction, layout.wrap));
        add("Row / col gap", &|| format!("{} / {} pt", num(layout.gap[0]), num(layout.gap[1])));
        add("Align / justify", &|| format!("{:?} / {:?}", layout.align, layout.justify));
        if let Some(alignment) = layout.align_self {
            add("Align self", &|| format!("{alignment:?}"));
        }
        add("Grow / shrink", &|| format!("{} / {}", num(layout.grow), num(layout.shrink)));
    }
    if let Some(c) = n.effective_fill {
        add("Fill", &|| c.hex());
    }
    if let Some(c) = n.text_color {
        add("Text", &|| c.hex());
        if let Some(backdrop) = cx.backdrop {
            add("Contrast", &|| {
                let ratio = contrast(c, backdrop);
                let large = n
                    .text_style
                    .as_ref()
                    .is_some_and(|t| t.size >= 24. || (t.size >= 18.66 && t.weight >= 700.));
                let (aa, aaa) = if large { (3., 4.5) } else { (4.5, 7.) };
                let grade = if ratio >= aaa {
                    "AAA"
                } else if ratio >= aa {
                    "AA"
                } else {
                    "below AA"
                };
                format!(
                    "{:.2} : 1  {grade}{}",
                    (ratio * 100.).floor() / 100.,
                    if large { " large" } else { "" }
                )
            });
        }
    }
}

fn overlap([x, y, w, h]: Rect, [u, v, a, b]: Rect) -> f32 {
    ((x + w).min(u + a) - x.max(u)).max(0.0) * ((y + h).min(v + b) - y.max(v)).max(0.0)
}

fn plate(e: El) -> El {
    e.radius(8.0)
        .fill(ink(DARK))
        .border(1.0, ink("#3e495d"))
        .shadow(5.0, 16.0, Color::BLACK.alpha(0.24))
}

struct Drawing {
    size: [f32; 2],
    px: f32,
    lines: Shape,
    reserved: Vec<Rect>,
    labels: Vec<El>,
}

impl Drawing {
    fn line(&mut self, axis: usize, a: f32, b: f32, cross: f32, color: Color) {
        let px = self.px;
        let edge = self.size[1 - axis];
        if edge < px || cross < 0.0 || cross > edge {
            return;
        }
        let limit = self.size[axis];
        let [a, b] = [a.clamp(0., limit), b.clamp(0., limit)];
        if a == b {
            return;
        }
        let c = ((cross / px).floor() * px + px * 0.5).min(edge - px * 0.5);
        let p = |n| if axis == 0 { [n, c] } else { [c, n] };
        self.lines = std::mem::take(&mut self.lines).segment(p(a), p(b), px, LineCap::Butt, color);
    }

    fn target(&mut self, n: &ElementInfo, color: Color, shade: bool) {
        let [x, y, w, h] = n.rect;
        if shade {
            let [l, t, a, b] = n.visible;
            self.lines = std::mem::take(&mut self.lines).rect([l, t, a, b], color.alpha(0.13));
        }
        for (axis, l, t, a, b) in [(0, x, y, w, h), (1, y, x, h, w)] {
            for c in [t, t + b] {
                self.line(axis, l, l + a, c, color);
            }
        }
    }

    fn bands(&mut self, n: &ElementInfo) {
        let [x, y, w, h] = n.rect;
        for (sides, color, out) in [(n.padding, ink(GREEN).alpha(0.22), 0.), (n.margin, ink(ORANGE).alpha(0.22), 1.)] {
            let [l, t, r, b] = sides.map(|v| v.max(0.));
            let (x0, y0, x1, y1) = (x - l * out, y - t * out, x + w + r * out, y + h + b * out);
            for strip in [
                [x0, y0, l, y1 - y0],
                [x1 - r, y0, r, y1 - y0],
                [x0 + l, y0, x1 - x0 - l - r, t],
                [x0 + l, y1 - b, x1 - x0 - l - r, b],
            ] {
                if strip[2] > 0. && strip[3] > 0. {
                    self.lines = std::mem::take(&mut self.lines).rect(strip, color);
                }
            }
        }
    }

    fn dimension(&mut self, axis: usize, a: f32, b: f32, c: f32, value: f32) {
        let color = ink(if value < 0.0 {
            RED
        } else if value == 0.0 {
            GREEN
        } else {
            ORANGE
        });
        self.line(axis, a, b, c, color);
        for end in [a, b] {
            self.line(1 - axis, c - 3.0, c + 3.0, end, color);
        }
        if a.min(b) > self.size[axis] || a.max(b) < 0.0 || c < 0.0 || c > self.size[1 - axis] {
            return;
        }
        let label = num(value);
        let w = label_width(&label);
        let m = (a.max(0.0).min(self.size[axis]) + b.max(0.0).min(self.size[axis])) * 0.5;
        let [x, y] = if axis == 0 { [m, c] } else { [c, m] };
        let shifts = if axis == 0 {
            [(0., -14.), (0., 14.), (0., -34.), (0., 34.), (0., -54.), (0., 54.)]
        } else {
            [
                (w / 2. + 5., 0.),
                (-w / 2. - 5., 0.),
                (w / 2. + 5., -12.),
                (w / 2. + 5., 12.),
                (-w / 2. - 5., -12.),
                (-w / 2. - 5., 12.),
            ]
        };
        let color = if value < 0. { ink("#ff8991") } else { color };
        self.label(label, color, shifts.map(|(dx, dy)| [x + dx - w / 2., y + dy - 8.]));
    }

    fn label(&mut self, label: String, color: Color, positions: impl IntoIterator<Item = [f32; 2]>) {
        let w = label_width(&label);
        for [l, t] in positions {
            let [l, t] = [l.round(), t.round()];
            let rect = [l - 1., t - 1., w + 2., 18.];
            if l < 1. || t < 1. || l + w >= self.size[0] || t + 16. >= self.size[1] || self.reserved.iter().any(|r| overlap(*r, rect) > 0.)
            {
                continue;
            }
            self.reserved.push(rect);
            self.labels.push(
                row()
                    .absolute(l, t)
                    .size(w, 16.)
                    .radius(4.)
                    .fill(ink(DARK))
                    .items_center()
                    .justify_center()
                    .child(text(label).font(TYPE.micro_mono).color(color)),
            );
            break;
        }
    }

    fn inspect(&mut self, d: &Design, n: &ElementInfo, parent: Option<&ElementInfo>, other: Option<&ElementInfo>) {
        let a = n.rect;
        let delta = other.map(|b| offsets(a, b.rect));
        if d.parents
            && other.is_none()
            && let Some(p) = parent
        {
            self.target(p, ink(VIOLET), false);
        }
        self.reserved.push(n.visible);
        self.target(n, ink(BLUE), true);
        if d.details {
            self.bands(n);
        }
        if let Some(b) = other {
            self.reserved.push(b.visible);
            self.target(b, ink(VIOLET), true);
        }
        for axis in 0..2 {
            let start = a[axis];
            let end = start + a[axis + 2];
            let center = (start + end) * 0.5;
            let cross = 1 - axis;
            let mid = a[cross] + a[cross + 2] * 0.5;
            for (i, pos) in [start, center, end].into_iter().enumerate() {
                let enabled = if i == 1 { d.centers } else { d.guides };
                if enabled {
                    let aligned = delta.is_some_and(|v| v[axis][i] == 0.);
                    let color = if aligned {
                        ink(GREEN)
                    } else {
                        ink(BLUE).alpha(if i == 1 { 0.46 } else { 0.8 })
                    };
                    self.line(cross, 0., self.size[cross], pos, color);
                }
            }
            if !d.measure {
                continue;
            }
            if let Some(b) = other {
                let l = b.rect[axis];
                let r = l + b.rect[axis + 2];
                let m = b.rect[cross] + b.rect[cross + 2] * 0.5;
                self.dimension(axis, start.max(l), end.min(r), (mid + m) * 0.5, gap(a, b.rect)[axis]);
            } else if let Some(p) = parent {
                let distances = edges(a, p.rect);
                let c = (n.visible[cross] + n.visible[cross + 2] * 0.5).clamp(0., self.size[cross]);
                self.dimension(axis, p.rect[axis], start, c, distances[axis]);
                self.dimension(axis, end, p.rect[axis] + p.rect[axis + 2], c, distances[axis + 2]);
            }
        }
    }
}

fn label_width(label: &str) -> f32 {
    label.chars().count() as f32 * 7. + 10.
}

pub(super) fn draw(
    d: &Design,
    nodes: &[ElementInfo],
    selected: Option<usize>,
    compare: Option<usize>,
    size: [f32; 2],
    cx: Context,
    k: &Kit,
) -> El {
    let scale = cx.scale;
    let [w, h] = size;
    let px = 1. / scale.max(0.1);
    let mut drawing = Drawing {
        size,
        px,
        lines: Shape::with_capacity(48),
        reserved: Vec::with_capacity(8),
        labels: Vec::with_capacity(5),
    };
    let (toolbar, rect) = panel::toolbar(d, size);
    drawing.reserved.push(rect);
    let mut root = el().absolute(0., 0.).w_full().h_full().a11y_hidden();
    if !d.paused {
        if d.grid > 0 {
            // Rune blends in linear light, so pale grid lines need less alpha on dark surfaces.
            let grid = k.c.text_base.alpha(if k.c.bg_base.luminance() < 0.25 { 0.015 } else { 0.10 });
            let step = d.grid as usize;
            let version = (
                size.map(f32::to_bits),
                px.to_bits(),
                step,
                [grid.r, grid.g, grid.b, grid.a].map(f32::to_bits),
            );
            root = root.child(rune::memo("rain-design-grid", version, || {
                let mut lines = Drawing {
                    size,
                    px,
                    lines: Shape::with_capacity(size.map(|extent| (extent.ceil() as usize).div_ceil(step)).iter().sum()),
                    reserved: Vec::new(),
                    labels: Vec::new(),
                };
                for axis in 0..2 {
                    for i in (0..size[1 - axis].ceil() as usize).step_by(step) {
                        lines.line(axis, 0., size[axis], i as f32, grid);
                    }
                }
                canvas(lines.lines).absolute(0., 0.).size(w, h)
            }));
        }
        if let Some(i) = selected {
            let n = &nodes[i];
            let other = compare.map(|j| &nodes[j]);
            drawing.inspect(d, n, n.parent.map(|p| &nodes[p]), other);
            panel::info(&mut drawing, d, nodes, i, other, cx);
        }
        drawing.manual(d);
    }
    root.child(canvas(drawing.lines).absolute(0., 0.).size(w, h))
        .children(drawing.labels)
        .child(toolbar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_preserve_subpixel_offsets_without_negative_zero() {
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(-0.0004), "-0.0004");
        assert_eq!(num(0.0004), "0.0004");
        assert_eq!(num(-1.125), "-1.125");
        assert_eq!(num(42.50), "42.5");
        assert_eq!(num(120.), "120");
    }

    #[test]
    fn contrast_matches_wcag_and_truncates_at_the_threshold() {
        let cut = |text, backdrop| (contrast(text, backdrop) * 100.).floor() / 100.;
        assert_eq!(cut(Color::WHITE, Color::BLACK), 21.);
        assert_eq!(cut(Color::BLACK, Color::WHITE), 21.);
        assert_eq!(cut(Color::WHITE.alpha(0.), Color::WHITE), 1.);
        let read = |hex: &str| {
            let node = ElementInfo {
                text_color: Some(ink(hex)),
                ..ElementInfo::stub("label")
            };
            let cx = Context {
                backdrop: Some(Color::WHITE),
                scale: 1.,
            };
            let mut out = String::new();
            style_fields(&node, cx, |label, value| {
                if label == "Contrast" {
                    out = value();
                }
            });
            out
        };
        assert_eq!(read("#767676"), "4.54 : 1  AA");
        assert_eq!(read("#777777"), "4.47 : 1  below AA");
    }

    #[test]
    fn painted_boxes_report_edges_between_device_pixels() {
        let read = |rect, scale, fill: Color| {
            let node = ElementInfo {
                rect,
                fill,
                ..ElementInfo::stub("box")
            };
            let cx = Context { backdrop: None, scale };
            let mut out = None;
            style_fields(&node, cx, |label, value| {
                if label == "Off pixel" {
                    out = Some(value());
                }
            });
            out
        };
        assert_eq!(read([10.5, 4., 20., 8.25], 2., Color::WHITE), Some("B -0.5 px".into()));
        assert_eq!(
            read([10.5, 4., 20., 8.25], 1., Color::WHITE),
            Some("L -0.5  R -0.5  B 0.25 px".into())
        );
        assert_eq!(read([10.5, 4., 20., 8.], 2., Color::WHITE), None);
        assert_eq!(read([10.3, 4., 20., 8.], 1., Color::TRANSPARENT), None);
    }

    #[test]
    fn bands_cover_padding_inside_and_margin_outside_without_empty_strips() {
        let mut drawing = Drawing {
            size: [300., 140.],
            px: 1.,
            lines: Shape::new(),
            reserved: vec![],
            labels: vec![],
        };
        let mut node = ElementInfo {
            rect: [40., 30., 100., 50.],
            ..ElementInfo::stub("box")
        };
        drawing.bands(&node);
        assert!(drawing.lines.is_empty());
        node.padding = [4., 0., 6., 8.];
        node.margin = [0., 12., 0., -3.];
        drawing.bands(&node);
        let green = ink(GREEN).alpha(0.22);
        let orange = ink(ORANGE).alpha(0.22);
        let expected = Shape::new()
            .rect([40., 30., 4., 50.], green)
            .rect([134., 30., 6., 50.], green)
            .rect([44., 72., 90., 8.], green)
            .rect([40., 18., 100., 12.], orange);
        assert_eq!(drawing.lines, expected);
    }

    #[test]
    fn tight_measurements_respect_each_other_and_the_toolbar() {
        let mut drawing = Drawing {
            size: [300., 140.],
            px: 0.5,
            lines: Shape::new(),
            reserved: vec![[0., 108., 300., 32.]],
            labels: vec![],
        };
        for axis in 0..2 {
            for value in [-2., 0., 2.] {
                drawing.dimension(axis, 80., 80. + value, 80., value);
            }
        }
        assert!(drawing.labels.len() >= 3);
        for (i, r) in drawing.reserved.iter().enumerate() {
            assert!(drawing.reserved[..i].iter().all(|s| overlap(*r, *s) == 0.));
            assert!(r[0] >= 0. && r[1] >= 0. && r[0] + r[2] <= drawing.size[0] && r[1] + r[3] <= drawing.size[1]);
        }
    }
}

#[cfg(test)]
mod style_tests {
    use super::*;

    #[test]
    fn style_readout_uses_resolved_type_and_separates_borders_from_padding() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                let mut font = TYPE.label;
                font.size = 16.;
                font.weight = 600.;
                font.line_height = 0.;
                font.tracking = -0.25;
                font.italic = true;
                row()
                    .key("panel")
                    .gaps(8., 12.)
                    .pl(6.)
                    .pt(4.)
                    .pr(7.)
                    .pb(9.)
                    .border(1., Color::WHITE)
                    .child(text("Example").key("title").font(font))
            },
            (320., 240.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        let nodes = rt.elements();
        let read = |key: &str| {
            let node = nodes.iter().find(|n| n.key.as_deref() == Some(key)).unwrap();
            let mut fields = std::collections::HashMap::new();
            let cx = Context {
                backdrop: Some(Color::BLACK),
                scale: 2.,
            };
            style_fields(node, cx, |label, value| {
                fields.insert(label, value());
            });
            fields
        };
        let panel = read("panel");
        assert_eq!(panel["Padding LTRB"], "6  4  7  9 pt");
        assert_eq!(panel["Border LTRB"], "1  1  1  1 pt");
        assert_eq!(panel["Row / col gap"], "8 / 12 pt");
        let title = read("title");
        assert!(title["Font"].ends_with("600 italic"));
        assert_eq!(title["Size / line"], "16 / 20 pt");
        assert_eq!(title["Tracking"], "-0.25 pt");
    }
}

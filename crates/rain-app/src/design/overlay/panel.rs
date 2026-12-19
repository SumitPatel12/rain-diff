use super::*;
use rune::col;

pub(super) fn toolbar(d: &Design, [w, h]: [f32; 2]) -> (El, Rect) {
    use crate::design::marks::Tool;

    let title = if d.paused {
        "Paused"
    } else if d.marks.tool != Tool::Inspect {
        "Measure"
    } else if d.pin.is_some() {
        "Pinned"
    } else {
        "Design"
    };
    let help = if d.paused {
        "Space resume"
    } else if d.marks.tool != Tool::Inspect {
        "Arrows nudge · Del remove"
    } else if d.pin.is_some() {
        "Alt compare"
    } else {
        "Click to pin"
    };
    let full = w >= 616. && !d.paused;
    let width = w.min(if d.paused {
        212.
    } else if full {
        600.
    } else {
        354.
    });
    let height = if d.paused { 32.0_f32 } else { 52. }.min(h);
    let x = ((w - width) * 0.5).round();
    let y = if d.marks.tool == Tool::Inspect && d.point.is_some_and(|[_, p]| p > h - height - 16.) {
        12.0_f32.min(h - height)
    } else {
        (h - height - 12.).max(0.)
    };
    let hint = |label, on| text(label).font(TYPE.micro).color(ink(if on { "#88cbff" } else { MUTED }));
    let mut options = row()
        .h(26.)
        .w_full()
        .items_center()
        .justify_center()
        .gap(10.)
        .child(el().size(7., 7.).radius(4.).fill(ink(if d.paused { ORANGE } else { BLUE })))
        .child(text(title).font(TYPE.label).color(Color::WHITE));
    if full && d.marks.tool == Tool::Inspect {
        for (key, on) in [
            ("G guides", d.guides),
            ("C centre", d.centers),
            ("P parent", d.parents),
            ("M gaps", d.measure),
            ("D info", d.details),
        ] {
            options = options.child(hint(key, on));
        }
    }
    if !d.paused && (full || w >= 250.) {
        let grid = match d.grid {
            4 => "B 4pt",
            8 => "B 8pt",
            _ => "B grid",
        };
        options = options.child(hint(grid, d.grid != 0)).child(hint("S snap", d.marks.snap));
    }
    if w > 205. {
        options = options.child(hint(help, false));
    }
    if full {
        options = options.child(hint("Space pause", false));
    }
    let mut bar = plate(col()).absolute(x, y).size(width, height).justify_center().child(options);
    if !d.paused {
        let mut tools = row().w_full().h(22.).items_center().justify_center().gap(10.);
        for (key, tool) in [
            ("I inspect", Tool::Inspect),
            ("H horizontal", Tool::Horizontal),
            ("V vertical", Tool::Vertical),
            ("R rectangle", Tool::Rectangle),
        ] {
            tools = tools.child(hint(key, d.marks.tool == tool));
        }
        if w >= 280. {
            tools = tools.child(hint("Esc", false));
        }
        bar = bar.child(tools);
    }
    (bar, [x, y, width, height])
}

fn name(n: &ElementInfo) -> &str {
    n.key.as_deref().or(n.trace_name).unwrap_or(n.role)
}

fn pair(x: f32, y: f32) -> String {
    format!("{} × {}", num(x), num(y))
}

fn field(label: &'static str, value: String, color: &str) -> El {
    row()
        .w_full()
        .h(18.)
        .items_center()
        .gap(8.)
        .child(text(label).font(TYPE.micro).color(ink(MUTED)))
        .child(text(value).font(TYPE.micro_mono).color(ink(color)).truncate_middle().min_w(0.))
}

fn offset_row(label: &'static str, values: [f32; 3]) -> El {
    let mut line = row()
        .w_full()
        .h(18.)
        .items_center()
        .gap(5.)
        .child(text(label).font(TYPE.micro).color(ink(MUTED)));
    for v in values {
        line = line.child(
            text(num(v))
                .font(TYPE.micro_mono)
                .color(if v == 0. { ink(GREEN) } else { Color::WHITE }),
        );
    }
    line
}

const WHITE: &str = "#ffffff";

pub(super) fn info(draw: &mut Drawing, d: &Design, nodes: &[ElementInfo], i: usize, other: Option<&ElementInfo>, cx: Context) {
    let n = &nodes[i];
    let [x, y, w, h] = n.rect;
    let [sw, sh] = draw.size;
    let width = (sw - 16.).clamp(0., if d.details || other.is_some() { 308. } else { 268. });
    let limit = ((sh - 76.) / 18.) as usize;
    if limit == 0 || width < 140. {
        return;
    }
    let mut fields = Vec::with_capacity(limit.min(if d.details { 24 } else { 8 }));
    let mut crumbs = std::iter::successors(n.parent, |&j| nodes[j].parent)
        .map(|j| name(&nodes[j]))
        .take(4)
        .collect::<Vec<_>>();
    crumbs.reverse();
    if !crumbs.is_empty() {
        fields.push(
            text(crumbs.join("  ›  "))
                .w_full()
                .h(18.)
                .font(TYPE.micro)
                .color(ink("#ceb2ff"))
                .truncate_head(),
        );
    }
    fields.push(
        row()
            .w_full()
            .h(18.)
            .items_center()
            .justify_between()
            .gap(6.)
            .child(
                text(name(n).to_owned())
                    .font(TYPE.label)
                    .color(ink("#88cbff"))
                    .truncate_middle()
                    .min_w(0.),
            )
            .child(text(format!("{} pt", pair(w, h))).font(TYPE.label).color(Color::WHITE)),
    );
    fields.push(field("Window", format!("X {}    Y {}", num(x), num(y)), WHITE));
    if let Some(b) = other {
        fields.push(field("Compare", format!("{}   {}", pair(b.rect[2], b.rect[3]), name(b)), "#ceb2ff"));
        if d.measure {
            let [dx, dy] = gap(n.rect, b.rect);
            let description = |v: f32| format!("{} {}", if v < 0. { "overlap" } else { "gap" }, num(v.abs()));
            fields.push(field("X / Y", format!("{}   {}", description(dx), description(dy)), "#ffc487"));
        }
        let [dx, dy] = offsets(n.rect, b.rect);
        fields.push(offset_row("Δ left / centre / right", dx));
        fields.push(offset_row("Δ top / centre / bottom", dy));
    } else if let Some(j) = n.parent {
        let p = nodes[j].rect;
        let [l, t, r, b] = edges(n.rect, p);
        if d.measure {
            fields.push(field(
                "Edges",
                format!("L {}  T {}  R {}  B {}", num(l), num(t), num(r), num(b)),
                if [l, t, r, b].iter().any(|v| *v < 0.) {
                    "#ff8991"
                } else {
                    "#ffc487"
                },
            ));
        }
        if d.details {
            fields.push(field(
                "Parent",
                format!("{}   X {}  Y {}", pair(p[2], p[3]), num(l), num(t)),
                "#ceb2ff",
            ));
        }
    }
    if d.details {
        if n.visible.iter().zip(n.rect).any(|(v, r)| (v - r).abs() >= 0.0005) {
            let [l, t, a, b] = n.visible;
            fields.push(field("Visible", format!("{}   X {}  Y {}", pair(a, b), num(l), num(t)), WHITE));
        }
        fields.push(field(
            "Radius",
            format!("{}    Opacity {}%", num(n.radius), num(n.opacity * 100.)),
            WHITE,
        ));
        style_fields(n, cx, |label, value| {
            if fields.len() < limit {
                fields.push(field(label, value(), WHITE));
            }
        });
        if fields.len() < limit {
            fields.push(field("Role", n.role.to_owned(), WHITE));
        }
        if fields.len() < limit
            && let Some(trace) = n.trace_name
        {
            fields.push(field("Trace", trace.to_owned(), WHITE));
        }
        if fields.len() < limit
            && let Some(help) = &n.help
        {
            fields.push(field("Tooltip", help.lines().collect::<Vec<_>>().join(" "), WHITE));
        }
        if fields.len() < limit {
            fields.push(field("Path", n.path.clone(), WHITE));
        } else {
            fields.truncate(limit - 1);
            let shortcut = if cfg!(target_os = "macos") { "Cmd+C" } else { "Ctrl+C" };
            fields.push(field("More fields", format!("{shortcut} copies all"), "#88cbff"));
        }
    }
    fields.truncate(limit);
    let height = fields.len() as f32 * 18. + 18.;
    let [u, v, a, b] = n.visible;
    let [px, py] = d.point.unwrap_or([u, v]);
    let mut best = f32::INFINITY;
    let mut anchor = [0., 0.];
    for l in [px + 22., px - width - 22., u + a + 14., u - width - 14., 8., sw - width - 8.] {
        for t in [py + 24., py - height - 24., v + b + 14., v - height - 14., 8., sh - height - 8.] {
            let l = l.clamp(8., (sw - width - 8.).max(8.)).round();
            let t = t.clamp(8., sh - height - 8.).round();
            let rect = [l, t, width, height];
            let dist = (l + width / 2. - px).hypot(t + height / 2. - py);
            let cost = dist
                + 100. * overlap(rect, [px - 10., py - 10., 20., 20.])
                + draw.reserved.iter().map(|r| overlap(*r, rect) * 20.).sum::<f32>();
            if cost < best {
                best = cost;
                anchor = [l, t];
            }
        }
    }
    draw.labels.push(
        plate(col())
            .absolute(anchor[0], anchor[1])
            .size(width, height)
            .px(11.)
            .py(8.)
            .children(fields),
    );
}

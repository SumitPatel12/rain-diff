use super::*;
use crate::design::marks::Mark;

impl Drawing {
    pub(super) fn manual(&mut self, d: &Design) {
        let mut positions = [Vec::new(), Vec::new()];
        let preview = d.marks.guide_preview(d.point, self.size, d.grid);
        let placed = d.marks.visible().map(|(m, selected)| (m, selected, false));
        for (mark, selected, is_preview) in placed.chain(preview.map(|m| (m, true, true))) {
            let color = ink(GREEN);
            let stroke = if is_preview {
                color.alpha(0.45)
            } else if selected {
                color
            } else {
                color.alpha(0.68)
            };
            match mark {
                Mark::Guide { axis, at } if at <= self.size[axis] => {
                    if is_preview && positions[axis].contains(&at) {
                        continue;
                    }
                    let cross = 1 - axis;
                    self.line(cross, 0., self.size[cross], at, stroke);
                    let name = if axis == 0 { "X" } else { "Y" };
                    let label = format!("{name} {} pt", num(at));
                    let w = label_width(&label);
                    let [sw, sh] = self.size;
                    let x = (at + 5.).min(sw - w - 2.);
                    let y = (at + 5.).min(sh - 18.);
                    let choices = if axis == 0 {
                        [[x, 4.], [x, 24.], [x, 44.], [x, sh - 24.]]
                    } else {
                        [[4., y], [sw - w - 4., y], [4., at - 21.], [sw - w - 4., at - 21.]]
                    };
                    self.label(label, color, choices);
                    positions[axis].push(at);
                }
                Mark::Rectangle(rect) => self.measure_rectangle(rect, stroke, color, selected),
                Mark::Guide { .. } => {}
            }
        }
        for (axis, guides) in positions.iter_mut().enumerate() {
            guides.sort_unstable_by(f32::total_cmp);
            for pair in guides.windows(2) {
                self.dimension(axis, pair[0], pair[1], self.size[1 - axis] * 0.5, pair[1] - pair[0]);
            }
        }
    }

    fn measure_rectangle(&mut self, [x, y, w, h]: Rect, stroke: Color, color: Color, selected: bool) {
        let [sw, sh] = self.size;
        let [right, bottom] = [x + w, y + h];
        if x > sw || y > sh {
            return;
        }
        for at in [x, right] {
            self.line(1, y, bottom, at, stroke);
        }
        for at in [y, bottom] {
            self.line(0, x, right, at, stroke);
        }
        if selected {
            for at_x in [x, right] {
                for at_y in [y, bottom] {
                    self.line(0, at_x - 3., at_x + 3., at_y, color);
                    self.line(1, at_y - 3., at_y + 3., at_x, color);
                }
            }
        }
        let [x_label, y_label, width, height] = [x, y, w, h].map(num);
        let label = format!("({x_label}, {y_label}) · {width} × {height} pt");
        let width = label_width(&label);
        let left = x.min(sw - width - 2.).max(2.);
        self.label(
            label,
            color,
            [[left, y - 20.], [left, bottom + 4.], [left, y + 4.], [left, sh - 18.]],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_strokes_clip_to_the_window_at_device_pixel_scale() {
        let mut drawing = Drawing {
            size: [20., 24.],
            px: 0.5,
            lines: Shape::new(),
            reserved: vec![],
            labels: vec![],
        };
        let color = ink(GREEN);
        drawing.measure_rectangle([10., 15., 25., 25.], color, color, false);
        let expected = Shape::new().segment([10.25, 15.], [10.25, 24.], 0.5, LineCap::Butt, color).segment(
            [10., 15.25],
            [20., 15.25],
            0.5,
            LineCap::Butt,
            color,
        );
        assert_eq!(drawing.lines, expected);
        assert!(drawing.labels.is_empty());
    }
}

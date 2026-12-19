use super::*;
use crate::design::marks::Mark;

impl Drawing {
    pub(super) fn manual(&mut self, d: &Design) {
        let mut positions = [Vec::new(), Vec::new()];
        let preview = d.marks.guide_preview(d.point, self.size, d.grid);
        let placed = d.marks.visible().map(|(m, selected)| (m, selected, false));
        for (Mark { axis, at }, selected, is_preview) in placed.chain(preview.map(|m| (m, true, true))) {
            let color = ink(GREEN);
            let stroke = if is_preview {
                color.alpha(0.45)
            } else if selected {
                color
            } else {
                color.alpha(0.68)
            };
            if at > self.size[axis] {
                continue;
            }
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
        for (axis, guides) in positions.iter_mut().enumerate() {
            guides.sort_unstable_by(f32::total_cmp);
            for pair in guides.windows(2) {
                self.dimension(axis, pair[0], pair[1], self.size[1 - axis] * 0.5, pair[1] - pair[0]);
            }
        }
    }
}

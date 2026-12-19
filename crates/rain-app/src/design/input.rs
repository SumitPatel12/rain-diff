use rune::{Cursor, El, Key, KeyEvent, Phase, Tx, el};

use super::{Design, Inspectable, Tool};

impl Design {
    pub(crate) fn toggle(&mut self) {
        *self = Self {
            enabled: !self.enabled,
            ..Self::default()
        };
    }

    fn escape(&mut self) {
        if self.marks.cancel_drag() || self.marks.set_tool(Tool::Inspect) {
            return;
        }
        if self.pin.take().is_some() {
            self.history.clear();
        } else {
            self.toggle();
        }
    }

    pub(crate) fn key<S: Inspectable>(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let inspect = ev.is_command('i') || (ev.mods.cmd && tx.key_base() == Some('i'));
        if ev.mods.alt && !ev.mods.shift && inspect {
            if !tx.key_repeat() {
                self.toggle();
            }
            return true;
        }
        if !self.enabled {
            return false;
        }

        let mut changed = self.alt != ev.mods.alt;
        self.alt = ev.mods.alt;
        let manual = self.marks.tool != Tool::Inspect;
        let plain = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.logo && !ev.mods.alt;
        if plain && matches!(&ev.key, Key::Text(t) if t == " ") {
            if tx.key_repeat() {
                tx.live_only();
            } else {
                self.paused = !self.paused;
                self.marks.cancel_drag();
            }
            return true;
        }
        if self.paused && ev.key != Key::Escape {
            return false;
        }
        if !self.paused && ev.is_command('c') {
            if !manual && let Some(report) = self.report() {
                tx.copy(report);
            } else {
                tx.live_only();
            }
            return true;
        }
        match &ev.key {
            Key::Escape if !tx.key_repeat() => {
                self.escape();
                changed = true;
            }
            Key::Delete | Key::Backspace if plain => changed |= self.marks.delete(ev.mods.shift),
            Key::Up | Key::Down | Key::Left | Key::Right if manual => {
                if plain {
                    let axis = usize::from(matches!(ev.key, Key::Up | Key::Down));
                    let step = if ev.mods.shift { 10. } else { 1. };
                    let delta = if matches!(ev.key, Key::Down | Key::Right) { step } else { -step };
                    changed |= self.marks.nudge(axis, delta, self.frame.get_mut().size);
                }
            }
            Key::Up | Key::Down | Key::Left | Key::Right => {
                let key = ev.key.clone();
                tx.read_elements(move |s: &mut S, nodes, _| s.design_mut().select_from_tree(nodes, Some(&key)));
                changed = true;
            }
            Key::Text(t) if plain && !tx.key_repeat() => {
                let letter = match t.as_bytes() {
                    [letter] => letter.to_ascii_lowercase(),
                    _ => 0,
                };
                changed |= match letter {
                    b'i' => self.marks.set_tool(Tool::Inspect),
                    b'h' => self.marks.set_tool(Tool::Horizontal),
                    b'v' => self.marks.set_tool(Tool::Vertical),
                    b'r' => self.marks.set_tool(Tool::Rectangle),
                    b's' => toggle(&mut self.marks.snap),
                    b'g' => toggle(&mut self.guides),
                    b'c' => toggle(&mut self.centers),
                    b'p' => toggle(&mut self.parents),
                    b'm' => toggle(&mut self.measure),
                    b'd' => toggle(&mut self.details),
                    b'b' => {
                        self.grid = match self.grid {
                            0 => 4,
                            4 => 8,
                            _ => 0,
                        };
                        true
                    }
                    _ => false,
                };
            }
            _ => {}
        }
        if !changed {
            tx.live_only();
        }
        true
    }

    pub(super) fn shield<S: Inspectable + 'static>(&self, content: El) -> El {
        el().key("rain-design")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .modal(false, |s: &mut S| s.design_mut().escape())
            .modal_scroll_through(true)
            .focusable(true)
            .no_focus_ring()
            .label("Design Mode")
            .cursor(Cursor::Crosshair)
            .on_key(|s: &mut S, ev, tx| s.design_mut().key::<S>(ev, tx))
            .on_pointer_move_local(|s: &mut S, p, tx| {
                let d = s.design_mut();
                let old = d.point;
                let p = p.window();
                d.point = Some([p.x, p.y]);
                let size = d.frame.get_mut().size;
                if d.marks.tool != Tool::Inspect && d.marks.guide_preview(old, size, d.grid) == d.marks.guide_preview(d.point, size, d.grid)
                {
                    tx.live_only();
                }
            })
            .on_drag(|s: &mut S, drag, tx| {
                let d = s.design_mut();
                let point = drag.window;
                if !d.enabled || d.paused {
                    tx.live_only();
                } else if d.marks.tool != Tool::Inspect {
                    d.point = Some(point);
                    if !d.marks.drag(drag, d.frame.get_mut().size, d.grid) {
                        tx.live_only();
                    }
                } else if drag.phase == Phase::Down {
                    if d.frame.get_mut().point == Some(point) {
                        d.select(point);
                    } else {
                        d.point = Some(point);
                        tx.read_elements(|s: &mut S, nodes, _| s.design_mut().select_from_tree(nodes, None));
                    }
                } else {
                    tx.live_only();
                }
            })
            .on_secondary_press(|_: &mut S, _, _| {})
            .child(content.inert().a11y_hidden())
    }
}

fn toggle(option: &mut bool) -> bool {
    *option = !*option;
    true
}

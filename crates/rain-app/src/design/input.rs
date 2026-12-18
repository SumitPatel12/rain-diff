use rune::{Cursor, El, Key, KeyEvent, Phase, Tx, el};

use super::{Design, Inspectable};

impl Design {
    pub(crate) fn toggle(&mut self) {
        *self = Self {
            enabled: !self.enabled,
            ..Self::default()
        };
    }

    fn escape(&mut self) {
        if self.pin.take().is_some() {
            self.history.clear();
        } else {
            self.toggle();
        }
    }

    pub(crate) fn key<S: Inspectable>(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let inspect = ev.is_command('i') || (cfg!(target_os = "macos") && ev.mods.cmd && tx.key_base() == Some('i'));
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
        let plain = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.logo && !ev.mods.alt;
        if plain && matches!(&ev.key, Key::Text(t) if t == " ") {
            if tx.key_repeat() {
                tx.live_only();
            } else {
                self.paused = !self.paused;
            }
            return true;
        }
        if self.paused && ev.key != Key::Escape {
            return false;
        }
        if !self.paused && ev.is_command('c') {
            if let Some(report) = self.report() {
                tx.copy(report);
            }
            return true;
        }
        match &ev.key {
            Key::Escape if !tx.key_repeat() => {
                self.escape();
                changed = true;
            }
            Key::Up | Key::Down | Key::Left | Key::Right => {
                let key = ev.key.clone();
                tx.read_elements(move |s: &mut S, nodes, _| s.design_mut().select_from_tree(nodes, Some(&key)));
                changed = true;
            }
            Key::Text(t) if plain && !tx.key_repeat() => {
                let option = match t.as_str() {
                    "g" | "G" => &mut self.guides,
                    "c" | "C" => &mut self.centers,
                    "p" | "P" => &mut self.parents,
                    "m" | "M" => &mut self.measure,
                    "d" | "D" => &mut self.details,
                    "b" | "B" => {
                        self.grid = match self.grid {
                            0 => 4,
                            4 => 8,
                            _ => 0,
                        };
                        return true;
                    }
                    _ => {
                        if !changed {
                            tx.live_only();
                        }
                        return true;
                    }
                };
                *option = !*option;
                changed = true;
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
            .on_pointer_move(|s: &mut S, p| s.design_mut().point = Some([p.x, p.y]))
            .on_drag(|s: &mut S, drag, tx| {
                if drag.phase == Phase::Down {
                    let d = s.design_mut();
                    let point = [drag.x, drag.y];
                    if d.frame.get_mut().point == Some(point) {
                        d.select(point);
                    } else {
                        d.point = Some(point);
                        tx.read_elements(|s: &mut S, nodes, _| s.design_mut().select_from_tree(nodes, None));
                    }
                }
            })
            .on_secondary_press(|_: &mut S, _, _| {})
            .child(content.inert().a11y_hidden())
    }
}

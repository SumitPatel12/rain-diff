//! One input boundary for every window. Rune cancels captures and restores focus
//! when a modal closes, including a text field behind the inspector.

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

    pub(crate) fn key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        // Rune normalizes Command on macOS and Control elsewhere. Avoid treating
        // AltGr text as an inspection shortcut.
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

        self.alt = ev.mods.alt;
        let plain = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.logo && !ev.mods.alt;
        if plain && matches!(&ev.key, Key::Text(t) if t == " ") {
            if !tx.key_repeat() {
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
            Key::Escape if !tx.key_repeat() => self.escape(),
            Key::Up | Key::Down | Key::Left | Key::Right => self.navigate(&ev.key),
            Key::Text(t) if plain && !tx.key_repeat() => match t.as_str() {
                "g" | "G" => self.guides = !self.guides,
                "c" | "C" => self.centers = !self.centers,
                "p" | "P" => self.parents = !self.parents,
                "m" | "M" => self.measure = !self.measure,
                "d" | "D" => self.details = !self.details,
                "b" | "B" => {
                    self.grid = match self.grid {
                        0 => 4,
                        4 => 8,
                        _ => 0,
                    }
                }
                _ => {}
            },
            _ => {}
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
            .on_key(|s: &mut S, ev, tx| s.design_mut().key(ev, tx))
            .on_pointer_move(|s: &mut S, p| s.design_mut().point = Some([p.x, p.y]))
            .on_drag(|s: &mut S, drag, _| {
                if drag.phase == Phase::Down {
                    s.design_mut().select([drag.x, drag.y]);
                }
            })
            .on_secondary_press(|_: &mut S, _, _| {})
            .child(content.inert().a11y_hidden())
    }
}

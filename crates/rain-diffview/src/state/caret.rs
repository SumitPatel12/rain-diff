//! The shared diff caret uses editor word boundaries and half-open Shift selections.

use rain_core::diff::Side;
use rune::Tx;

use super::vim::{FileLines, Visual, norm};
use super::{DiffState, LineRange, LineRef};
use crate::motion::{self, Lines};

/// Movement of the diff caret between graphemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caret {
    Left,
    Right,
    Up,
    Down,
    /// Previous word start.
    WordLeft,
    /// Next word start.
    WordRight,
    /// Next word end, as with Option+Right.
    WordEnd,
    /// First non-blank grapheme, or column zero when already there.
    Home,
    /// Start of the line, before indentation.
    LineStart,
    End,
    FileStart,
    FileEnd,
    PageUp,
    PageDown,
}

const PAGE: f32 = 0.9;

pub(super) fn caret_boundary(t: &str, col: usize) -> usize {
    if col >= t.len() { t.len() } else { norm(t, col) }
}

impl DiffState {
    /// Moves the caret, placing it on the first visible code line if it was absent.
    /// With `extend`, select the text between caret positions. A plain move keeps this
    /// selection until Escape or a click. Vim visual mode keeps extending it instead.
    pub fn caret(&mut self, key: Caret, extend: bool, tx: &mut Tx) -> bool {
        self.pending = super::Pending::default();
        if !self.ensure_cursor(tx) {
            if extend {
                self.start_caret_visual();
            }
            return self.cursor.is_some();
        }
        if extend {
            if self.visual.is_some_and(|v| v.end.is_some()) {
                self.end_visual();
            }
            self.start_caret_visual();
        } else if self.caret_visual
            && let (Some(v), Some((_, at))) = (self.visual, self.cursor)
            && v.end.is_none()
        {
            self.visual = Some(Visual {
                end: Some((at, self.col)),
                ..v
            });
        }
        match key {
            Caret::Left | Caret::Right | Caret::WordLeft | Caret::WordRight | Caret::WordEnd => {
                self.horizontal(key, tx);
            }
            Caret::Up | Caret::Down | Caret::PageUp | Caret::PageDown => {
                if let Some((_, _, t)) = self.cursor_line() {
                    self.want = match self.want {
                        super::Want::Here => super::Want::CaretCol(motion::column(t, self.col)),
                        super::Want::End => super::Want::CaretEnd,
                        super::Want::Col(c) => super::Want::CaretCol(c),
                        want => want,
                    };
                }
                match key {
                    Caret::Up | Caret::Down => {
                        self.cursor_steps(key == Caret::Down, 1, tx);
                    }
                    _ => self.half_page(key == Caret::PageDown, PAGE, tx),
                }
            }
            Caret::Home => self.move_in_line(
                |t, at| {
                    let first = motion::first_non_blank(t);
                    Some(if at == first { 0 } else { first })
                },
                tx,
            ),
            Caret::LineStart => self.move_in_line(|_, _| Some(0), tx),
            Caret::End => {
                self.want = super::Want::CaretEnd;
                if let Some((r, side, _)) = self.cursor_line() {
                    self.land_at_want(r, side, tx);
                }
            }
            Caret::FileStart | Caret::FileEnd => {
                let last = key == Caret::FileEnd;
                if let Some((r, side)) = self.file_edge_row(last, 0) {
                    self.want = if last { super::Want::CaretEnd } else { super::Want::Here };
                    self.land_at_want(r, side, tx);
                }
            }
        }
        true
    }

    fn horizontal(&mut self, key: Caret, tx: &mut Tx) {
        let Some((r, side, t)) = self.cursor_line() else { return };
        let mut line = (r, side);
        let mut at = caret_boundary(t, self.col);
        let lines = FileLines {
            st: self,
            f: self.rows[r as usize].file(),
            prefer: side,
        };
        if key == Caret::Left {
            if at == 0
                && let Some(prev) = lines.prev(line)
            {
                line = prev;
                at = lines.text(line).len();
            } else {
                at = motion::prev_grapheme(t, at);
            }
        } else if key == Caret::WordLeft {
            while at == 0 {
                let Some(prev) = lines.prev(line) else { break };
                line = prev;
                at = lines.text(line).len();
            }
            at = motion::editor_word_left(lines.text(line), at);
        } else if key == Caret::WordEnd {
            loop {
                let t = lines.text(line);
                if let Some(end) = motion::editor_word_end(t, at) {
                    at = end;
                    break;
                }
                let Some(next) = lines.next(line) else {
                    at = t.len();
                    break;
                };
                line = next;
                at = 0;
            }
        } else if at == t.len()
            && let Some(next) = lines.next(line)
        {
            line = next;
            at = 0;
        } else if key == Caret::Right {
            at = motion::next_grapheme(t, at);
        } else {
            at = motion::editor_word_right(t, at);
        }
        self.want = super::Want::Here;
        self.land(line.0, line.1, at, true, tx);
    }

    fn start_caret_visual(&mut self) {
        if self.visual.is_none() && self.cursor.is_some() {
            self.toggle_visual(false);
            self.caret_visual = true;
        }
    }

    /// Vim's block cursor steps by grapheme, wrapping past either end of a line.
    pub(super) fn step_chars(&mut self, forward: bool, n: u32, tx: &mut Tx) {
        let Some((r, side, t)) = self.cursor_line() else { return };
        let lines = FileLines {
            st: self,
            f: self.rows[r as usize].file(),
            prefer: side,
        };
        let (mut line, mut t, mut at) = ((r, side), t, norm(t, self.col));
        for _ in 0..n.max(1) {
            let next = motion::next_grapheme(t, at);
            if forward && next < t.len() {
                at = next;
            } else if !forward && at > 0 {
                at = motion::prev_grapheme(t, at);
            } else {
                let Some(to) = (if forward { lines.next(line) } else { lines.prev(line) }) else {
                    break;
                };
                line = to;
                t = lines.text(to);
                at = if forward { 0 } else { norm(t, usize::MAX) };
            }
        }
        self.want = super::Want::Here;
        self.land(line.0, line.1, at, true, tx);
    }

    /// Ctrl+A: every line of the cursor's file (else the one on screen), on the cursor's side.
    pub fn select_file(&mut self) -> bool {
        let prefer = self.cursor.map_or(Side::New, |(_, at)| at.side);
        let f = self.cursor.map_or(self.visible, |(f, _)| f);
        let Some(&header) = self.file_rows.get(f) else { return false };
        let end = self.file_rows.get(f + 1).copied().unwrap_or(self.rows.len() as u32);
        let lines = FileLines { st: self, f, prefer };
        let (Some(a), Some(b)) = (lines.step(header, true), lines.step(end, false)) else {
            return false;
        };
        let line = |(r, side): (u32, Side)| self.row_line(self.rows[r as usize], side).map(|n| LineRef::new(side, n));
        let (Some(start), Some(end)) = (line(a), line(b)) else {
            return false;
        };
        self.end_visual();
        self.span = None;
        self.selection = Some(LineRange { file: f, start, end });
        true
    }

    /// What Ctrl+C copies from the diff: the visual selection, the line selection, else the
    /// cursor's line. `None` while a text selection is up, which copies itself.
    pub fn copy_text(&self) -> Option<String> {
        if self.span.is_some() {
            return None;
        }
        if self.visual.is_some_and(|v| !v.line) {
            return self.visual_text();
        }
        if self.selection.is_some() {
            return self.selected_text();
        }
        let (r, side, _) = self.cursor_line()?;
        self.row_full(r, side).map(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::DiffMode;
    use crate::testing::from_texts;

    const TEXT: &str = "fn alpha(beta, gamma) {\n    let x = 1;\n\n    a,b;\n}\n";

    fn added(text: &str) -> DiffState {
        let mut st = DiffState::new(vec![from_texts("v.rs", "", text)]);
        st.cursor_step(true, &mut Tx::default());
        st
    }

    fn go(st: &mut DiffState, keys: &[Caret], extend: bool) -> (u32, usize) {
        for k in keys {
            st.caret(*k, extend, &mut Tx::default());
        }
        (st.cursor().unwrap().1.line, st.cursor_byte().unwrap())
    }

    #[test]
    fn arrows_home_end_and_words_move_as_an_editor_does() {
        use Caret::*;
        let mut st = added(TEXT);
        assert_eq!(go(&mut st, &[Right, Right], false), (1, 2));
        assert_eq!(go(&mut st, &[Down], false), (2, 2), "Down keeps the column");
        assert_eq!(go(&mut st, &[End], false), (2, 14));
        assert_eq!(go(&mut st, &[Right], false), (3, 0), "Right at the end wraps to the next line");
        assert_eq!(go(&mut st, &[Left], false), (2, 14), "Left at the start wraps back");
        assert_eq!(go(&mut st, &[Home], false), (2, 4), "Home: the first non-blank");
        assert_eq!(go(&mut st, &[Home], false), (2, 0), "then column 0");
        assert_eq!(go(&mut st, &[Home], false), (2, 4));
        assert_eq!(go(&mut st, &[WordRight], false), (2, 8));
        assert_eq!(go(&mut st, &[WordLeft], false), (2, 4));
        assert_eq!(go(&mut st, &[FileEnd], false), (5, 1));
        assert_eq!(go(&mut st, &[FileStart], false), (1, 0));
        assert_eq!(go(&mut st, &[Up], false), (1, 0), "nothing above the first line");
        assert_eq!(go(&mut st, &[Left], false), (1, 0));
        assert_eq!(go(&mut st, &[PageDown], false).0, 5, "a page past a short file stops at its end");
        assert_eq!(go(&mut st, &[PageUp], false).0, 1);
    }

    #[test]
    fn shift_extends_a_selection_that_copies_and_a_plain_key_leaves() {
        use Caret::*;
        let mut st = added(TEXT);
        go(&mut st, &[WordRight], false);
        go(&mut st, &[Right, Right, Right, Right, Right], true);
        assert!(st.visual().is_some_and(|v| !v.line));
        assert_eq!(st.copy_text().as_deref(), Some("alpha"));
        go(&mut st, &[Down], true);
        assert_eq!(st.copy_text().as_deref(), Some("alpha(beta, gamma) {\n    let "));
        go(&mut st, &[Left], false);
        assert!(st.visual().is_some(), "a plain arrow leaves a Shift selection");
        assert_eq!(st.copy_text().as_deref(), Some("alpha(beta, gamma) {\n    let "), "where it was");
        st.end_visual();
        assert_eq!(st.copy_text().as_deref(), Some("    let x = 1;"), "Esc drops it: the line");
        st.vim(crate::VimKey::Char('v'), &mut Tx::default());
        go(&mut st, &[Right], false);
        assert!(st.visual().is_some(), "an arrow moves on in Vim's own visual mode");
        st.end_visual();
        go(&mut st, &[End], true);
        st.take_visual_selection();
        assert!(st.visual().is_none());
        st.take_visual_selection();
        let sp = st.span_selection().expect("the composer's span survives a second call");
        assert_eq!((sp.start_line, sp.end_line, sp.text.as_str()), (2, 2, "x = 1;"));
    }

    #[test]
    fn editor_words_and_selection_keep_graphemes_whole() {
        use Caret::*;
        let mut st = added("e\u{301}lan, 👩‍💻  éclair\nlast");
        assert_eq!(go(&mut st, &[WordEnd], true), (1, "e\u{301}lan".len()));
        assert_eq!(st.copy_text().as_deref(), Some("e\u{301}lan"));
        assert_eq!(go(&mut st, &[WordEnd, WordEnd], true), (1, "e\u{301}lan, 👩‍💻".len()));
        assert_eq!(st.copy_text().as_deref(), Some("e\u{301}lan, 👩‍💻"));
        assert_eq!(go(&mut st, &[WordLeft, WordLeft], true), (1, "e\u{301}lan".len()));
        assert_eq!(st.copy_text().as_deref(), Some("e\u{301}lan"));
        st.end_visual();
        assert_eq!(go(&mut st, &[WordRight, WordRight], false), (1, "e\u{301}lan, 👩‍💻  ".len()));
        assert_eq!(go(&mut st, &[WordEnd, WordEnd], false), (2, "last".len()));
        assert_eq!(go(&mut st, &[WordLeft, WordLeft], true), (1, "e\u{301}lan, 👩‍💻  ".len()));
        assert_eq!(st.copy_text().as_deref(), Some("éclair\nlast"));
    }

    #[test]
    fn ctrl_a_selects_the_file_and_escape_clears_it() {
        let mut st = added(TEXT);
        assert!(st.select_file());
        let sel = st.selection().unwrap();
        assert_eq!((sel.start.line, sel.end.line), (1, 5));
        assert_eq!(st.copy_text().unwrap().lines().count(), 5);
        let esc = rune::KeyEvent {
            key: rune::Key::Escape,
            mods: rune::Mods::default(),
        };
        assert!(st.key(&esc, &mut Tx::default()));
        assert!(st.selection().is_none());
    }

    #[test]
    fn split_keeps_each_key_on_the_cursor_side() {
        let mut st = DiffState::new(vec![from_texts("s.rs", "let old_name = 1;\nkeep\n", "let new_name = 22;\nkeep\n")]);
        st.set_mode(DiffMode::Split);
        st.set_cursor(Some((0, LineRef::new(Side::Old, 1))));
        st.caret(Caret::End, false, &mut Tx::default());
        assert_eq!((st.cursor().unwrap().1.side, st.cursor_byte()), (Side::Old, Some(17)));
        st.caret(Caret::Right, false, &mut Tx::default());
        assert_eq!(st.cursor().unwrap().1, LineRef::new(Side::Old, 2));
        st.set_cursor(Some((0, LineRef::new(Side::New, 1))));
        st.caret(Caret::End, true, &mut Tx::default());
        assert_eq!(st.copy_text().as_deref(), Some("let new_name = 22;"));
    }
}

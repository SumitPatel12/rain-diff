use rune::Tx;

use super::{DiffState, LineRef, Row, Side, caret::caret_boundary, vim};

/// A diff visit within one file, independent of that file's index in the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReadingPosition {
    caret: Option<(LineRef, usize)>,
    anchor: Anchor,
    inset: f32,
    measured_inset: Option<f32>,
    horizontal: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Anchor {
    Header,
    Note,
    Gap(u32),
    Line(LineRef),
}

impl ReadingPosition {
    /// The caret's side and line, when the visit had a caret.
    pub fn line(self) -> Option<LineRef> {
        self.caret.map(|(at, _)| at)
    }

    /// Whether a file jump to the header would leave the viewport in place.
    pub fn at_file_start(self) -> bool {
        self.anchor == Anchor::Header && self.inset.abs() < 1.0
    }

    /// Replaces the estimated offset with the virtual list's measurement for this row.
    /// Pass the file index at capture time. Measurements for other rows are ignored.
    pub fn measure_anchor(&mut self, file: usize, key: &str, inset: f32) {
        let Some((index, tag, n)) = DiffState::parse_row_key(key) else {
            return;
        };
        let anchor = match (tag, n) {
            ("", None) => Anchor::Header,
            (".note", None) => Anchor::Note,
            (".g", Some(gap)) => Anchor::Gap(gap),
            (".o" | ".c", Some(n)) => Anchor::Line(LineRef::new(Side::Old, n)),
            (".n", Some(n)) => Anchor::Line(LineRef::new(Side::New, n)),
            _ => return,
        };
        if index as usize == file && anchor == self.anchor {
            self.measured_inset = Some(inset);
        }
    }

    /// Whether these locations in the same file have the same anchor and caret.
    pub fn same_place(self, other: Self) -> bool {
        self.anchor == other.anchor
            && self.caret == other.caret
            && (self.inset - other.inset).abs() < 1.0
            && (self.horizontal - other.horizontal).abs() < 1.0
    }
}

impl DiffState {
    /// Captures the on-screen caret's file, or the visible file when the caret is offscreen.
    pub fn reading_position(&self) -> Option<(usize, ReadingPosition)> {
        let caret = self
            .cursor
            .zip(self.cursor_row())
            .filter(|&(_, r)| self.visible_rows.is_empty() || self.visible_rows.contains(&(r as usize)));
        let file = caret.map_or(self.visible, |((file, _), _)| file);
        let header = *self.file_rows.get(file)? as usize;
        let top = self.visible_rows.start;
        let row = self
            .rows
            .get(top)
            .filter(|r| !self.visible_rows.is_empty() && r.file() == file)
            .map(|_| top)
            .or_else(|| caret.map(|(_, r)| r as usize))
            .unwrap_or(header);
        let anchor = match self.rows[row] {
            Row::File(_) => Anchor::Header,
            Row::Note(_) => Anchor::Note,
            Row::Gap { gap, .. } => Anchor::Gap(gap),
            row => [Side::Old, Side::New]
                .into_iter()
                .find_map(|side| self.row_line(row, side).map(|n| Anchor::Line(LineRef::new(side, n))))
                .unwrap_or(Anchor::Header),
        };
        let inset = if self.visible_rows.is_empty() {
            0.0
        } else {
            self.row_y(row) - self.scroll_offset()
        };
        Some((
            file,
            ReadingPosition {
                caret: caret.map(|((_, at), _)| (at, self.col)),
                anchor,
                inset,
                measured_inset: None,
                horizontal: self.scroll_offset_x(),
            },
        ))
    }

    /// Restores a visit using the current rows, falling back to the file header when its lines
    /// disappeared. `scroll_key` names the view's viewport for horizontal scrolling.
    pub fn restore_reading_position(&mut self, file: usize, place: ReadingPosition, scroll_key: &str, tx: &mut Tx) {
        if file >= self.files.len() {
            return;
        }
        if let Some((at, _)) = place.caret {
            self.open_line(file, at);
        }
        if let Anchor::Line(at) = place.anchor {
            self.open_line(file, at);
        }
        let caret = place
            .caret
            .and_then(|(at, col)| Some((at, col, self.row_of(file, at.side, at.line)?)));
        self.set_cursor(caret.map(|(at, _, _)| (file, at)));
        if let Some((at, col, row)) = caret
            && let Some(text) = self.row_text(row, at.side)
        {
            self.col = caret_boundary(text, col);
        }
        let anchor = match place.anchor {
            Anchor::Line(at) => self.row_of(file, at.side, at.line),
            Anchor::Gap(gap) => self
                .gap_row(file, gap)
                .filter(|&r| matches!(self.rows.get(r as usize), Some(Row::Gap { f, gap: g }) if *f as usize == file && *g == gap)),
            Anchor::Note => Some(self.file_rows[file] + 1).filter(|&r| self.rows.get(r as usize) == Some(&Row::Note(file as u32))),
            Anchor::Header => Some(self.file_rows[file]),
        };
        if let Some(row) = anchor {
            let key = self.key_of(self.rows[row as usize]);
            tx.scroll_key_to(key, place.measured_inset.unwrap_or(place.inset));
            self.nav = Some(caret.map_or(row, |(_, _, r)| r));
        } else if let Some((_, _, row)) = caret {
            self.reveal_below_header(row, tx);
            self.nav = Some(row);
        } else {
            self.scroll_to_file(file, tx);
        }
        if !self.wraps() {
            tx.scroll_to_x(scroll_key, place.horizontal);
        }
        self.want = vim::Want::Here;
        self.visible = file;
    }
}

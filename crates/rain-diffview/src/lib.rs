//! A virtualized unified or split reader derived from rune-kit's MIT-licensed diff module (see VENDORED.md).
//! [DiffState] projects shared rain-core files into rows and tracks selections, anchors and expanded context.
//! [DiffView] draws nearby rows with syntax highlighting, lazy word changes and annotations.
//! In split mode an added or deleted file uses the full width.

#[cfg(test)]
extern crate self as rain_diffview;

mod lex;
mod model;
mod motion;
#[doc(hidden)]
pub mod myers;
mod pairing;
mod state;
mod view;

#[cfg(test)]
#[path = "../tests/common/patch.rs"]
mod testing;

pub use lex::{Carry, Lexer};
pub use model::{hunk_header, language};
pub use state::{
    Align, Annotation, Caret, DiffMode, DiffState, EXPAND_STEP, Expand, FILE_GAP, FileTexts, LINE_CAP, Layout, LineRange, LineRef, Metrics,
    Moved, Opened, PreparedTexts, ReadingPosition, SpanSelection, Spot, Vim, VimKey, Visual, drawn_part, layout_builds, rekeys,
    row_keys_built, word_diffs,
};
pub use view::{DiffColors, DiffView, SCROLL_KEY, fold_builds, line_builds, line_bytes};

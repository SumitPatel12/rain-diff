//! Design Mode's stand-in when the `design-mode` feature is off: windows hold an empty state,
//! no key or frame reaches an inspector, and nothing is drawn over the window.

use rune::{El, KeyEvent, Tx};
use rune_kit::Kit;

#[allow(dead_code)]
pub(crate) trait Inspectable: 'static {
    fn design(&self) -> &Design;
    fn design_mut(&mut self) -> &mut Design;
}

impl Inspectable for crate::App {
    fn design(&self) -> &Design {
        &self.design
    }
    fn design_mut(&mut self) -> &mut Design {
        &mut self.design
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Design {
    pub(crate) enabled: bool,
    pub(crate) paused: bool,
    #[allow(dead_code)]
    pub(crate) alt: bool,
}

impl Design {
    pub(crate) fn key<S: Inspectable>(&mut self, _: &KeyEvent, _: &mut Tx) -> bool {
        false
    }
}

pub(crate) fn attach<S: Inspectable>(_: &S, root: El, _: f32, _: &Kit) -> El {
    root
}

pub(crate) fn watch<S: Inspectable>(app: rune::App<S>) -> rune::App<S> {
    app
}

//! Drawing a view headless for a test, as the playground draws a story.

use crate::kit::kit;
use crate::tokens::space;
use rune::{App, AppSpec, El, ElementInfo, Env, el};
use rune_kit::Kit;

/// A view and whether it draws in dark mode.
type Drawn = Option<(fn(&Kit) -> El, bool)>;

/// The elements `view` draws, headless, in light or dark mode.
pub(crate) fn drawn(view: fn(&Kit) -> El, dark: bool) -> Vec<ElementInfo> {
    let size = (space::XL * space::XL, space::XL * space::XL);
    let draw = |drawn: &Drawn, _: &mut _| drawn.map_or_else(el, |(view, dark)| view(&kit(dark)));
    let app = App::new(AppSpec::new("Story", size, || None, draw)).init(move || Some((view, dark)));
    let mut rt = app.headless_runtime(size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt.elements()
}

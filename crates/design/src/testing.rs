//! Drawing a view headless for a test, as the playground draws a story.

use crate::kit::kit;
use rune::{App, AppSpec, Cx, El, ElementInfo, Env, Runtime, el};
use rune_kit::Kit;

/// The size of a drawing, narrow enough that long text wraps.
const DRAWING: (f32, f32) = (256.0, 256.0);
/// The size of a window a test acts on.
const WINDOW: (f32, f32) = (640.0, 640.0);

/// A view and whether it draws in dark mode.
type Drawn = Option<(fn(&Kit) -> El, bool)>;

/// The elements `view` draws, headless, in light or dark mode.
pub(crate) fn drawn(view: fn(&Kit) -> El, dark: bool) -> Vec<ElementInfo> {
    let draw = |drawn: &Drawn, _: &mut _| drawn.map_or_else(el, |(view, dark)| view(&kit(dark)));
    let app =
        App::new(AppSpec::new("Story", DRAWING, || None, draw)).init(move || Some((view, dark)));
    open(app, DRAWING, dark).elements()
}

/// A headless window drawing `view` on the state `init` makes, for a test that acts on it.
pub(crate) fn window<S: 'static>(
    init: fn() -> S,
    view: fn(&S, &mut Cx<S>) -> El,
    dark: bool,
) -> Runtime<S> {
    open(
        App::new(AppSpec::new("Story", WINDOW, init, view)),
        WINDOW,
        dark,
    )
}

fn open<S: 'static>(app: App<S>, size: (f32, f32), dark: bool) -> Runtime<S> {
    let mut rt = app.headless_runtime(size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

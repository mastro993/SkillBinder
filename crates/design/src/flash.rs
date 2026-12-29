//! Atom. A flash: a see-through `accent-soft` fill over its parent that fades out once, drawing
//! the eye to something that just moved there, such as a skill brought back into a list. A new
//! key plays it again.

use crate::kit::Extra;
use crate::tokens::opacity;
use rune::{Beat, El, MotionIntent, Sequence, el};
use rune_kit::Kit;

/// How long the fill takes to fade out, in seconds.
pub const FADE: f64 = 0.28;

/// From half see-through to gone, at a steady rate.
static BEATS: [Beat; 2] = [
    Beat::new(0.0).opacity(opacity::INACTIVE),
    Beat::new(FADE).opacity(0.0),
];

/// The flash keyed `key`, pinned over its parent's padding box. Add it as the parent's last child
/// so it draws over the content; it takes no pointer and no assistive technology reads it.
pub fn flash(key: impl Into<String>, k: &Kit) -> El {
    el().key(key.into())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(k.ext::<Extra>().accent_soft)
        .sequence(Sequence::new(&BEATS))
        .motion_intent(MotionIntent::PULSE)
        .a11y_hidden()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::tokens::space;
    use rune::{App, AppSpec, Env, col};

    /// The flash's opacity over a row, `at` seconds after it is first drawn.
    fn opacity_after(at: f64) -> f32 {
        let size = (space::XL * space::XL, space::XL * space::XL);
        let view = |_: &Option<()>, _: &mut _| {
            let k = kit(false);
            col().w_full().h(space::LIST_ROW).child(flash("flash", &k))
        };
        let app = App::new(AppSpec::new("Flash", size, || None, view)).init(|| Some(()));
        let mut rt = app.headless_runtime(size, Env::new(false, 1.0));
        rt.frame(0.0);
        rt.frame(at);
        let flash = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("flash"));
        flash.map_or(0.0, |e| e.opacity)
    }

    #[test]
    fn it_covers_its_parent_half_see_through_and_fades_out_once() {
        let start = opacity_after(0.0);
        assert!((start - opacity::INACTIVE).abs() < f32::EPSILON, "{start}");
        let halfway = opacity_after(FADE / 2.0);
        assert!(0.0 < halfway && halfway < start, "{halfway}");
        assert_eq!(opacity_after(FADE * 2.0), 0.0);
    }
}

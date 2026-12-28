//! A workspace's icon: its image, or its glyph in its color. Until the image is ready, or if it
//! cannot be decoded, the glyph shows.

use crate::presets::{preset_ink, workspace_glyph};
use crate::state::State;
use rune::{Color, El, SurfaceFit, el, icon};
use rune_kit::Kit;
use skillbinder_design::tokens::radius;
use skillbinder_proto::Workspace;

/// `workspace`'s image on its color, once it is ready, or its glyph in its color, `size` points
/// square. A glyph without a color takes `ink`.
pub(crate) fn workspace_icon(
    s: &State,
    workspace: &Workspace,
    ink: Color,
    size: f32,
    k: &Kit,
) -> El {
    let color = workspace.color.map(|color| preset_ink(Some(color), k));
    let path = workspace.image.as_deref();
    let Some(image) = path.and_then(|path| s.images.ready(path)) else {
        return icon(workspace_glyph(workspace.icon), size)
            .color(color.unwrap_or(ink))
            .a11y_hidden();
    };
    let drawn = el()
        .size(size, size)
        .clip_rounded(radius::XS)
        .pixels_fit(image, SurfaceFit::Fill);
    // A transparent image shows the workspace's color behind it.
    match color {
        Some(color) => drawn.fill(color),
        None => drawn,
    }
}

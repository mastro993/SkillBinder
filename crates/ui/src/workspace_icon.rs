//! A workspace's icon: its image, or its glyph in its color. Rune's image cache decodes each image
//! off the UI thread, and the state holds a handle for every one the snapshot's workspaces name,
//! so each decodes once. Until one is ready, or if it cannot be decoded, the glyph shows.

use crate::presets::{preset_ink, workspace_glyph};
use crate::state::State;
use rune::{Color, El, Image, ImageCache, SurfaceFit, Waker, el, icon};
use rune_kit::Kit;
use skillbinder_design::tokens::{icon as glyph, radius};
use skillbinder_proto::{AppSnapshot, Workspace};
use std::collections::BTreeMap;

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
    let image = path.and_then(|path| s.images.icon(path, color, size));
    image.unwrap_or_else(|| {
        icon(workspace_glyph(workspace.icon), size)
            .color(color.unwrap_or(ink))
            .a11y_hidden()
    })
}

#[derive(Default)]
pub(crate) struct Images {
    cache: Option<ImageCache>,
    held: BTreeMap<String, Image>,
}

impl Images {
    /// Starts the cache, which wakes the app as an image becomes ready.
    pub(crate) fn start(&mut self, waker: Waker, snapshot: &AppSnapshot) {
        self.cache = Some(ImageCache::new(waker));
        self.follow(snapshot);
    }

    /// Holds a handle for every image `snapshot`'s workspaces name, and drops the others.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let Some(cache) = &self.cache else {
            return;
        };
        let named: Vec<&str> = snapshot
            .workspaces
            .iter()
            .filter_map(|workspace| workspace.image.as_deref())
            .collect();
        self.held.retain(|path, _| named.contains(&path.as_str()));
        for path in named {
            if !self.held.contains_key(path) {
                let image = cache.file(path, glyph::LG, 1.0);
                self.held.insert(path.to_owned(), image);
            }
        }
    }

    /// The image at `path`, `size` points square, once it is ready, on `tile` where a
    /// transparent image shows it: the workspace's color.
    fn icon(&self, path: &str, tile: Option<Color>, size: f32) -> Option<El> {
        let image = self.held.get(path);
        let image = image.filter(|image| image.is_ready() && image.error().is_none())?;
        let icon = el()
            .size(size, size)
            .clip_rounded(radius::XS)
            .pixels_fit(image.pixels(), SurfaceFit::Fill);
        let icon = match tile {
            Some(color) => icon.fill(color),
            None => icon,
        };
        Some(icon)
    }
}

//! Workspace image icons: Rune's image cache decodes each off the UI thread, and the state holds a
//! handle for every image the snapshot's workspaces name, so each decodes once. Until one is
//! ready, or if it cannot be decoded, the row shows its glyph.

use rune::{Color, El, Image, ImageCache, SurfaceFit, Waker, el};
use skillbinder_design::tokens::{icon as glyph, radius};
use skillbinder_proto::AppSnapshot;
use std::collections::BTreeMap;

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
                let image = cache.file(path, glyph::MD, 1.0);
                self.held.insert(path.to_owned(), image);
            }
        }
    }

    /// The image at `path`, drawn as a row's icon once it is ready, on `tile` where a
    /// transparent image shows it: the workspace's color.
    pub(super) fn icon(&self, path: &str, tile: Option<Color>) -> Option<El> {
        let image = self.held.get(path);
        let image = image.filter(|image| image.is_ready() && image.error().is_none())?;
        let icon = el()
            .size(glyph::MD, glyph::MD)
            .clip_rounded(radius::XS)
            .pixels_fit(image.pixels(), SurfaceFit::Fill);
        let icon = match tile {
            Some(color) => icon.fill(color),
            None => icon,
        };
        Some(icon)
    }
}

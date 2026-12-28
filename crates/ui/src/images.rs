//! The image files the interface draws: workspaces' icons and catalog creators' avatars. Rune's
//! image cache decodes each off the UI thread, and the state holds a handle for every one the
//! snapshot names, so each decodes once.

use rune::{Image, ImageCache, Pixels, Waker};
use skillbinder_design::tokens::icon as glyph;
use skillbinder_proto::AppSnapshot;
use std::collections::{BTreeMap, BTreeSet};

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

    /// Holds a handle for every image `snapshot` names, and drops the others.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let Some(cache) = &self.cache else {
            return;
        };
        let named = named(snapshot);
        self.held.retain(|path, _| named.contains(path.as_str()));
        for path in named {
            if !self.held.contains_key(path) {
                let image = cache.file(path, glyph::LG, 1.0);
                self.held.insert(path.to_owned(), image);
            }
        }
    }

    /// The image at `path`, once it is decoded.
    pub(crate) fn ready(&self, path: &str) -> Option<&Pixels> {
        let image = self.held.get(path);
        let image = image.filter(|image| image.is_ready() && image.error().is_none())?;
        Some(image.pixels())
    }
}

/// The paths of the images `snapshot` names.
fn named(snapshot: &AppSnapshot) -> BTreeSet<&str> {
    let workspaces = snapshot.workspaces.iter();
    let icons = workspaces.filter_map(|workspace| workspace.image.as_deref());
    let creators = snapshot.explore.catalog.iter().flat_map(|c| &c.creators);
    let avatars = creators.filter_map(|creator| creator.avatar.as_deref());
    icons.chain(avatars).collect()
}

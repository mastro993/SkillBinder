//! The image files the interface draws: workspaces' icons and catalog creators' avatars. Rune's
//! image cache decodes each off the UI thread, and the state holds a handle for every one the
//! snapshot names, so each decodes once. A refreshed catalog may have replaced an avatar at its
//! path, so its avatars are read again.

use rune::{Image, ImageCache, Pixels, Waker};
use skillbinder_design::tokens::icon as glyph;
use skillbinder_proto::{AppSnapshot, Catalog};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct Images {
    cache: Option<ImageCache>,
    held: BTreeMap<String, Held>,
    /// The catalog whose avatars `held` holds.
    catalog: Option<Arc<Catalog>>,
}

/// One file's image, and the one it takes the place of, which shows until it is ready.
struct Held {
    image: Image,
    before: Option<Image>,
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
        let load = |path: &str| cache.file(path, glyph::LG, 1.0);
        let named = named(snapshot);
        self.held.retain(|path, _| named.contains(path.as_str()));
        let catalog = &snapshot.explore.catalog;
        if self.catalog.as_ref().map(Arc::as_ptr) != catalog.as_ref().map(Arc::as_ptr) {
            for path in avatars(snapshot) {
                if let Some(held) = self.held.get_mut(path) {
                    // Rune shares images by path, so the old one has to go first.
                    cache.evict(held.image.id());
                    let old = std::mem::replace(&mut held.image, load(path));
                    if shows(&old) {
                        held.before = Some(old);
                    }
                }
            }
            self.catalog.clone_from(catalog);
        }
        for path in named {
            if !self.held.contains_key(path) {
                let (image, before) = (load(path), None);
                self.held.insert(path.to_owned(), Held { image, before });
            }
        }
    }

    /// Lets go of each image whose replacement is decoded, which wakes the app.
    pub(crate) fn settle(&mut self) {
        for held in self.held.values_mut() {
            if held.before.is_some() && shows(&held.image) {
                held.before = None;
            }
        }
    }

    /// The image at `path`, once it is decoded.
    pub(crate) fn ready(&self, path: &str) -> Option<&Pixels> {
        let held = self.held.get(path)?;
        let shown = match shows(&held.image) {
            true => &held.image,
            false => held.before.as_ref()?,
        };
        Some(shown.pixels())
    }
}

/// Whether `image` is decoded.
fn shows(image: &Image) -> bool {
    image.is_ready() && image.error().is_none()
}

/// The paths of the images `snapshot` names.
fn named(snapshot: &AppSnapshot) -> BTreeSet<&str> {
    let workspaces = snapshot.workspaces.iter();
    let icons = workspaces.filter_map(|workspace| workspace.image.as_deref());
    icons.chain(avatars(snapshot)).collect()
}

fn avatars(snapshot: &AppSnapshot) -> impl Iterator<Item = &str> {
    let creators = snapshot.explore.catalog.iter().flat_map(|c| &c.creators);
    creators.filter_map(|creator| creator.avatar.as_deref())
}

#[cfg(test)]
mod tests {
    use super::Images;
    use crate::snapshot_query::fixture::Fixture;
    use skillbinder_proto::{AppSnapshot, Catalog, Creator};
    use std::io::{Seek, Write};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    const RED: [u8; 3] = [255, 0, 0];
    const BLUE: [u8; 3] = [0, 0, 255];

    fn draw(file: &mut tempfile::NamedTempFile, [r, g, b]: [u8; 3]) {
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'>\
             <rect width='8' height='8' fill='rgb({r},{g},{b})'/></svg>"
        );
        let written = file
            .as_file()
            .set_len(0)
            .and_then(|()| file.rewind())
            .and_then(|()| file.write_all(svg.as_bytes()));
        assert!(written.is_ok(), "{written:?}");
    }

    fn catalog(avatar: &str, name: &str) -> AppSnapshot {
        let mut snapshot = Fixture::new().build();
        snapshot.explore.catalog = Some(Arc::new(Catalog {
            creators: vec![Creator {
                id: "northwind".to_owned(),
                name: name.to_owned(),
                avatar: Some(avatar.to_owned()),
            }],
            ..Catalog::default()
        }));
        snapshot
    }

    fn color(images: &Images, path: &str) -> Option<[u8; 3]> {
        let (_, _, rgba) = images.ready(path)?.to_rgba()?;
        Some([rgba[0], rgba[1], rgba[2]])
    }

    fn until(images: &Images, path: &str, wanted: [u8; 3]) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while color(images, path) != Some(wanted) {
            assert!(Instant::now() < deadline, "never {wanted:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn a_refreshed_catalog_shows_the_avatar_that_replaced_the_old_one_at_its_path() {
        let Ok(mut file) = tempfile::NamedTempFile::new() else {
            panic!("a temporary file");
        };
        draw(&mut file, RED);
        let path = file.path().display().to_string();
        let mut images = Images::default();
        images.start(Arc::new(|| ()), &catalog(&path, "Northwind"));
        until(&images, &path, RED);

        draw(&mut file, BLUE);
        images.follow(&catalog(&path, "Northwind Labs"));
        assert!(color(&images, &path).is_some(), "no gap while it decodes");
        until(&images, &path, BLUE);
        images.settle();
        assert!(images.held[&path].before.is_none(), "one copy is kept");
        assert_eq!(color(&images, &path), Some(BLUE));
    }
}

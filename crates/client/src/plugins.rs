//! Agents' plugins (ADR 0034, 0041): read beside the scan on launch and focus and after your agents
//! change, published once each read lands; a plugin's README and its skills' SKILL.md are read
//! when their page opens.

use crate::{Client, Shared};
use skillbinder_proto::*;
use std::sync::Arc;

impl Client {
    /// Reads your plugin agents' plugins in the background, then publishes them; a failure shows
    /// as the background error, while one agent's unreadable records show on the Plugins tab.
    pub(crate) fn spawn_plugin_read(&self) {
        let client = self.clone();
        self.shared.runtime.spawn(async move {
            let read = client.shared.engine.read_plugins().await;
            if let Err(error) = read.and_then(|()| client.shared.publish_plugins()) {
                client.background_error(error);
            }
        });
    }
    /// Plugin `id`'s README.
    pub async fn preview_plugin(&self, id: PluginId) -> AppResult<PluginFile> {
        self.shared.engine.preview_plugin(id).await
    }
    /// The SKILL.md of plugin `id`'s skill `slug`.
    pub async fn preview_plugin_skill(&self, id: PluginId, slug: String) -> AppResult<PluginFile> {
        self.shared.engine.preview_plugin_skill(id, slug).await
    }
}

impl Shared {
    /// Publishes the last plugin read without waiting on the worker.
    fn publish_plugins(&self) -> AppResult<()> {
        let plugins = self.engine.current_plugins()?;
        self.snapshots.send_if_modified(|current| {
            if current.plugins == plugins {
                return false;
            }
            let mut next = (**current).clone();
            next.plugins = plugins;
            next.generation = current.generation + 1;
            *current = Arc::new(next);
            true
        });
        Ok(())
    }
}

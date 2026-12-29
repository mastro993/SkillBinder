//! A plugin skill's page, read-only, and where a plugin's pages go once the plugin is gone.

use super::{FSTACK, caveman, click, fstack, route, snapshot, tab};
use crate::pages::library::LibraryTab;
use crate::snapshot_query::fixture::id;
use crate::state::{Nav, Route};
use crate::testing::World;
use skillbinder_proto::{AppSnapshot, PluginAgent};

/// The app on plugin `id`'s page, opened from the Plugins tab.
fn on_plugin(id: &str) -> World {
    let mut world = super::on_tab(snapshot());
    click(&mut world, &format!("plugin-{id}"));
    world
}

/// The app on the page of plugin `id`'s skill `slug`, opened from the plugin's page.
fn on_skill(id: &str, slug: &str) -> World {
    let mut world = on_plugin(id);
    click(&mut world, &format!("plugin-skill-{slug}"));
    world
}

#[test]
fn a_plugin_skills_page_reads_from_its_plugin_and_opens_it() {
    let mut world = on_skill(FSTACK, "tdd");
    assert_eq!(world.text_of("plugin-skill-name").as_deref(), Some("tdd"));
    let description = world.text_of("plugin-skill-description");
    assert_eq!(description.as_deref(), Some("The tdd skill."));
    let from = world.text_of("plugin-skill-from-label");
    assert_eq!(from.as_deref(), Some("From plugin fstack"));
    assert!(
        !world.shows("plugin-skill-also-in-library"),
        "the library has no tdd"
    );
    let crumbs = ["crumb-library", "crumb-plugins", "crumb-plugin"];
    assert!(crumbs.iter().all(|crumb| world.shows(crumb)));
    click(&mut world, "plugin-skill-from");
    assert_eq!(route(&world), Some(Route::Plugin(fstack().id)));
}

#[test]
fn a_plugin_skill_the_library_also_holds_says_so_and_has_no_controls() {
    let mut world = on_skill("caveman", "caveman");
    let also = world.text_of("plugin-skill-also-in-library-label");
    assert_eq!(also.as_deref(), Some("Also in Library"));
    let controls = ["place-trigger", "reinstall-caveman", "update-page-caveman"];
    assert!(
        controls.iter().all(|key| world.keys(key).is_empty()),
        "read-only"
    );
    click(&mut world, "plugin-skill-also-in-library");
    assert_eq!(route(&world), Some(Route::Library));
    assert_eq!(tab(&world), Some(LibraryTab::All));
    assert!(world.shows(&format!("skill-row-{}", id("caveman"))));
}

#[test]
fn a_plugin_skill_page_falls_back_to_the_plugins_tab_once_its_plugin_is_gone() {
    let mut world = on_skill(FSTACK, "tdd");
    let mut gone = snapshot();
    gone.plugins.plugins = vec![caveman()];
    world.publish(gone);
    assert_eq!(route(&world), Some(Route::Library));
    assert_eq!(tab(&world), Some(LibraryTab::Plugins));
}

#[test]
fn a_skill_its_plugin_no_longer_ships_falls_back_to_the_plugin() {
    let mut world = on_skill(FSTACK, "tdd");
    let mut shrunk = snapshot();
    let mut plugin = fstack();
    plugin.skills.retain(|skill| skill.slug != "tdd");
    shrunk.plugins.plugins = vec![caveman(), plugin];
    world.publish(shrunk);
    assert_eq!(route(&world), Some(Route::Plugin(fstack().id)));
}

#[test]
fn a_plugin_uninstalled_from_its_last_agent_stays_until_left_then_back_opens_the_tab() {
    let mut world = on_plugin(FSTACK);
    let mut gone = snapshot();
    gone.plugins.plugins = vec![caveman()];
    world.publish(gone);
    assert_eq!(route(&world), Some(Route::Plugin(fstack().id)), "it stays");
    let claude = world.text_of("plugin-agent-claude-code-detail");
    assert_eq!(claude.as_deref(), Some("Not installed"));
    assert!(
        !world.shows("plugin-agent-claude-code-install"),
        "nothing to install from"
    );
    click(&mut world, "nav-settings");
    world.rt.state.navigate(Nav::back);
    world.frame();
    world.frame();
    assert_eq!(route(&world), Some(Route::Library));
    assert_eq!(tab(&world), Some(LibraryTab::Plugins));
}

/// The open page's newest read of its README or SKILL.md.
fn read(world: &World) -> Option<rune::machine::Attempt> {
    world.rt.state.window.as_ref()?.pages.plugins.read
}

/// The world with fstack's installs narrowed to those `keep` holds.
fn with_installs(keep: impl Fn(&skillbinder_proto::PluginInstall) -> bool) -> AppSnapshot {
    let mut changed = snapshot();
    let mut plugin = fstack();
    plugin.installs.retain(keep);
    changed.plugins.plugins = vec![caveman(), plugin];
    changed
}

#[test]
fn a_page_reads_its_file_again_once_another_install_holds_its_plugin() {
    for mut world in [on_plugin(FSTACK), on_skill(FSTACK, "tdd")] {
        let first = read(&world);
        assert!(first.is_some(), "it read when it opened");
        let mut off = with_installs(|_| true);
        off.plugins.plugins[1].installs[1].off = true;
        world.publish(off);
        assert_eq!(read(&world), first, "the same install still holds it");
        // Uninstalling 0.9.0 leaves GitHub Copilot's 0.8.0, whose folder holds the files now.
        world.publish(with_installs(|install| {
            install.agent != PluginAgent::ClaudeCode
        }));
        assert_ne!(read(&world), first, "it reads the older install's file");
    }
}

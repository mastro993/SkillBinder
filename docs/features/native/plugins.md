# Plugins

Library's Plugins tab lists the plugins your plugin agents have installed, with a page for each plugin and for each of its skills, all read-only; All skills and your agents' pages list the plugins' skills beside library skills ([Library rows](library-rows.md#plugin-skills)) ([spec](../../specs/plugins.md), ADR 0034, ADR 0041; [architecture](../../architecture/native-plugins.md)). Claude Code is the first plugin agent; Install, Update, and Uninstall come in later slices. SkillBinder never writes a plugin's files or an agent's settings.

## Reading

- Plugins are read on launch, when the window regains focus, and after your agents change in Settings. Only your agents' plugins are read: turning Claude Code off removes its plugins from the list at once, its files untouched.
- Only plugins installed for the user are listed; a plugin installed for one project is not.
- A plugin installed in several agents is one plugin when its name and its own repository and folder match, or, where no location is recorded, its name and marketplace.
- An agent whose records can't be read, such as a malformed `installed_plugins.json`, shows "Couldn't read Claude Code's plugins" above the list, its reason in a tooltip and its cause in the log (`WARN plugins plugins unreadable`); the other agents' plugins still list, and the tab never reads "No plugins" for it. A marketplace whose own listing can't be read only loses its plugins' repository details: they still list, and the log says why (`WARN plugins marketplace unreadable`).

## Plugins tab

Library's header tabs read All skills, Plugins with the puzzle glyph and the number of plugins, a divider, then the folders. Plugins shows also with no plugin agent chosen. Like a folder tab, it lasts the session and is not part of Back and Forward.

The tab has its own search field, "Search plugins", which filters by plugin name. Each plugin is one row in one card, sorted by name: the puzzle glyph on a muted tile, its name and source (the marketplace's name, or "Local"), its description on one line, then "10 skills", the logos of the agents that have it, and a chevron. A row opens the plugin's page. Three placeholder rows show while the first read runs, "No plugins" with the puzzle glyph when nothing is installed, and "No plugins match" with the search glyph when the search keeps none.

## Plugin page

The page is one scroll, crumbed Library › Plugins › fstack, where Library opens All skills and Plugins the tab. Its header shows the puzzle glyph, the plugin's name and description, its source with the package glyph, its repository with the GitHub glyph, which opens in the browser, and the highest installed version as a chip.

- **Agents** lists each of your plugin agents, by name, with its logo and status: "Installed · 0.9.0", with " · Off" when the agent turned the plugin off, or "Not installed".
- **Skills** lists the plugin's skills by slug with their one-line description and a count; a row opens the skill's page. A plugin with none shows "No skills".
- **README** renders the plugin's `README.md` like a skill's SKILL.md: only web links open, and local links and remote images are not followed. A plugin without one has no README section; one over 128 KiB says so.

## Plugin skill page

The page is crumbed Library › Plugins › fstack › feature-design. It shows the skill's slug, its description, an outline "From plugin fstack" chip that opens the plugin's page, and, when the library holds a skill of the same slug, an outline "Also in Library" chip with the libraries glyph, which opens Library on All skills with its search and filters cleared, scrolled to that skill, then its front matter as a table and its SKILL.md, as a library skill's page does. There are no activation, preset, or workspace controls. Back returns to the plugin's page. When a read no longer lists the plugin, its pages fall back to the Plugins tab; a skill the plugin no longer ships falls back to the plugin's page, which reads its README again.

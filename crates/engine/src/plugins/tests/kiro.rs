//! Kiro CLI's row, read from records shaped as Kiro CLI 3.8.1 writes them, and its commands
//! against a fake `kiro-cli`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Kiro CLI's powers: `figma`, a `POWER.md` with steering and an MCP server, and `stripe`, an
    /// Agent Plugins package with a skill.
    pub(super) fn kiro(&self) {
        let powers = self.home().join(".kiro/powers");
        let figma = powers.join("installed/figma");
        write(
            &figma.join("POWER.md"),
            "---\nname: figma\ndisplayName: Design to code with Figma\ndescription: Connect \
             Figma designs to code.\nkeywords: [figma, design]\n---\n\n# Figma\n",
        );
        write(&figma.join("steering/implement-design.md"), "# Implement\n");
        let stripe = powers.join("installed/stripe");
        write(
            &stripe.join("plugin.json"),
            json!({"name": "stripe", "version": "8.4.10",
                "description": "Stripe agent plugin."})
            .to_string(),
        );
        skill(&stripe.join("skills"), "stripe-best-practices");
        write(
            &powers.join("installed.json"),
            json!({"installedPowers": [{"name": "figma"}, {"name": "stripe"}]}).to_string(),
        );
    }
}

#[test]
fn kiro_lists_its_powers_as_local_with_their_description_and_skills() {
    let world = World::new();
    world.kiro();
    let found = world.read(&["kiro-cli"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let figma = plugin(&found, "figma");
    assert_eq!(figma.source, PluginSource::Local);
    assert_eq!(figma.description, "Connect Figma designs to code.");
    assert!(figma.skills.is_empty());
    let stripe = plugin(&found, "stripe");
    assert_eq!(
        stripe.installs,
        [PluginInstall {
            agent: PluginAgent::KiroCli,
            version: Some("8.4.10".into()),
            off: false,
        }]
    );
    assert_eq!(stripe.skills[0].slug, "stripe-best-practices");
}

#[test]
fn kiro_cli_installs_nothing_from_skillbinder() {
    let world = World::new();
    world.kiro();
    let (plugins, ..) = setup_for(&world, &["claude-code", "kiro-cli"]);
    let current = plugins.current().unwrap();
    // Kiro CLI installs only from its own catalog or a folder (A2).
    let fstack = plugin_named(&current, "fstack");
    assert!(fstack.no_source.contains(&PluginAgent::KiroCli));
    let error = plugins
        .plan_install(&fstack.id, PluginAgent::KiroCli)
        .unwrap_err();
    assert_eq!(error.message, "No source to install from.");
}

#[cfg(unix)]
#[test]
fn kiro_cli_uninstalls_a_power_by_name_and_has_no_update() {
    let world = World::new();
    world.kiro();
    let (plugins, installers, bin) = setup_for(&world, &["kiro-cli"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "kiro-cli",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let change = |action| PluginChange {
        plugin: plugin_named(&plugins.current().unwrap(), "stripe")
            .id
            .clone(),
        agent: PluginAgent::KiroCli,
        action,
        confirmed: None,
    };
    assert_eq!(
        plugins
            .change(&installers, &change(PluginAction::Update), &world.log())
            .unwrap_err()
            .message,
        "Kiro CLI's installer can't do this."
    );
    plugins
        .change(&installers, &change(PluginAction::Uninstall), &world.log())
        .unwrap();
    assert_eq!(
        fs::read_to_string(&calls).unwrap(),
        "powers uninstall stripe\n"
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}

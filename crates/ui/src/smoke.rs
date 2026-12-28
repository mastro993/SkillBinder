//! The native smoke run (ADR 0046), in `native-test` builds only. On a thread of its own it walks
//! the real window through one route of each kind the world has, asserting what the presented
//! frames show, and fails on an error or fatal Rune diagnostic (ADR 0048). A route not on Rune
//! yet fails the run, unless `--allow-unported` skips it while pages are ported (ADR 0044).

mod driver;
mod explore;
mod import;
mod library;
mod place;
mod plugin;
mod settings;
mod skill;
mod strip;

use crate::pages::agents::skills::{split_universal, your_agents};
use crate::state::{Route, State};
use driver::{Driver, ensure};
use rune::App;
use skillbinder_proto::AppSnapshot;
use std::sync::{Arc, Mutex, PoisonError};

type Steps = fn(&Driver) -> Result<(), String>;

/// The library folder the run deletes through its dialog, which the world must have.
pub const FOLDER: &str = "Smoke";
/// A preset besides Default, which the world must have, so the run can switch presets.
pub const PRESET: &str = "Smoke";

/// A smoke run, before the app starts it.
pub struct Smoke {
    allow_unported: bool,
    outcome: Outcome,
}

/// How the run ended: what it checked, or why it failed.
#[derive(Clone, Default)]
pub struct Outcome(Arc<Mutex<Option<Result<String, String>>>>);

impl Outcome {
    /// What the run checked, or why it failed; a run the app quit before has failed.
    pub fn verify(&self) -> Result<String, String> {
        let ended = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        ended.unwrap_or_else(|| Err("the app quit before the run finished".to_owned()))
    }

    fn end(&self, result: Result<String, String>) {
        let mut ended = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ended.get_or_insert(result);
    }
}

impl Smoke {
    /// A run that fails on a page not on Rune yet, unless `allow_unported`.
    pub fn new(allow_unported: bool) -> Self {
        Self {
            allow_unported,
            outcome: Outcome::default(),
        }
    }

    /// Where the run records how it ended, for the app's quit to report.
    pub fn outcome(&self) -> Outcome {
        self.outcome.clone()
    }

    /// Starts the run as `app` starts, and quits the app once it ends.
    pub fn attach(self, app: App<State>) -> App<State> {
        let Self {
            allow_unported,
            outcome,
        } = self;
        let handle = app.handle();
        let driver = Driver::new(handle.clone());
        let ended = outcome.clone();
        let run = move || {
            ended.end(walk(&driver, allow_unported));
            driver.quit();
        };
        if let Err(error) = std::thread::Builder::new()
            .name("skillbinder-smoke".to_owned())
            .spawn(run)
        {
            outcome.end(Err(format!("the run could not start: {error}")));
            handle.quit();
        }
        app
    }
}

fn walk(driver: &Driver, allow_unported: bool) -> Result<String, String> {
    driver.expect("the window opens on Library", |_, frame| {
        ensure(frame.shows("library"), "Library is not on screen")
    })?;
    strip::steps(driver)?;
    let (mut checked, mut skipped) = (vec!["a preset switch".to_owned()], Vec::new());
    for (route, name) in driver.read(|s| named(s, routes(&s.snapshot)))? {
        let shown = route.clone();
        driver.act(move |s, _| s.navigate(|nav| nav.go(shown)));
        if let Some(steps) = steps(&route) {
            steps(driver)?;
            checked.push(name);
            continue;
        }
        let placeholder = format!("{name} is not on this build yet.");
        driver.expect(
            &format!("{name} shows the unported view"),
            move |_, frame| {
                ensure(
                    frame.text_of("unported") == Some(placeholder.as_str()),
                    "it shows something else",
                )
            },
        )?;
        if !allow_unported {
            return Err(format!(
                "{name} is not on Rune yet; --allow-unported skips it"
            ));
        }
        skipped.push(name);
    }
    let mut summary = format!("checked {}", checked.join(", "));
    if !skipped.is_empty() {
        summary.push_str(&format!("; skipped unported {}", skipped.join(", ")));
    }
    Ok(summary)
}

/// The steps that check the page `route` shows, or none for a page not on Rune yet.
fn steps(route: &Route) -> Option<Steps> {
    match route {
        Route::Explore => Some(explore::steps),
        Route::Library => Some(library::steps),
        Route::Skill(_) => Some(skill::steps),
        Route::Workspace(_) => Some(place::workspace),
        Route::Agent(_) | Route::Universal => Some(place::steps),
        Route::Plugin(_) => Some(plugin::steps),
        Route::PluginSkill(..) => Some(plugin::skill),
        Route::Settings => Some(settings::steps),
        Route::Sync => None,
    }
}

fn routes(snapshot: &AppSnapshot) -> Vec<Route> {
    let (universal, others) = split_universal(your_agents(&snapshot.agents), &snapshot.home);
    let skills = snapshot.library.iter().flat_map(|l| &l.library.skills);
    [
        Some(Route::Library),
        Some(Route::Explore),
        skills.map(|skill| Route::Skill(skill.id.clone())).next(),
        (snapshot.plugins.plugins.first()).map(|plugin| Route::Plugin(plugin.id.clone())),
        (snapshot.workspaces.first()).map(|workspace| Route::Workspace(workspace.id.clone())),
        (!universal.is_empty()).then_some(Route::Universal),
        others.first().map(|agent| Route::Agent(agent.id.clone())),
        Some(Route::Sync),
        Some(Route::Settings),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn named(s: &State, routes: Vec<Route>) -> Vec<(Route, String)> {
    let named = |route: Route| {
        let title = crate::shell::title(s, &route);
        (route, title)
    };
    routes.into_iter().map(named).collect()
}

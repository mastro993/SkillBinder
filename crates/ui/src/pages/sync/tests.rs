//! The page in the app, over snapshots and History pages a test makes, and over a real local
//! remote: another test world's own library, whose repository Git reaches by its folder.

mod dialogs;
mod history;
mod pending;
mod remote;
mod resolve;
mod setup;
mod status;

use super::history::answer;
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::{
    AppResult, AppSnapshot, ChangeKind, ChangedSkill, Conflict, ConflictSide, Incoming, Reason,
    RemoteConfig, SyncChange, SyncHistory, SyncSnapshot, SyncState,
};

const DEVICE: &str = "Studio";
const OTHER: &str = "MacBook Air";

/// Git and a remote on GitHub, in `state`.
fn connected(state: SyncState) -> AppSnapshot {
    let mut snapshot = Fixture::new().build();
    snapshot.bootstrap.git_version = Some("2.47.1".to_owned());
    snapshot.sync = SyncSnapshot {
        remote: Some(RemoteConfig {
            url: "git@github.com:ada/skills.git".to_owned(),
            branch: "main".to_owned(),
        }),
        state,
        device: DEVICE.to_owned(),
        head: Some("a".repeat(40)),
        ..SyncSnapshot::default()
    };
    snapshot
}

fn changed(slug: &str, kind: ChangeKind, reason: Reason) -> ChangedSkill {
    ChangedSkill {
        slug: slug.to_owned(),
        kind,
        reason: Some(reason),
    }
}

fn incoming(skills: Vec<ChangedSkill>) -> Option<Incoming> {
    Some(Incoming {
        devices: vec![OTHER.to_owned()],
        at: None,
        skills,
    })
}

/// This device added `docx` and changed `pdf`.
fn to_push() -> AppSnapshot {
    let mut snapshot = connected(SyncState::NeedsPush);
    snapshot.sync.local = vec![
        changed("docx", ChangeKind::Added, Reason::Installed),
        changed("pdf", ChangeKind::Changed, Reason::Outside),
    ];
    snapshot
}

/// Both sides changed `pdf` and `sql`, and this device added `docx`.
fn conflicted() -> AppSnapshot {
    let mut snapshot = to_push();
    let sync = &mut snapshot.sync;
    sync.state = SyncState::NeedsResolve;
    let edit = |slug| changed(slug, ChangeKind::Changed, Reason::Outside);
    sync.local.push(edit("sql"));
    sync.incoming = incoming(vec![edit("pdf"), edit("sql")]);
    let side = |version: &str, device: Option<&str>| ConflictSide {
        kind: ChangeKind::Changed,
        reason: Some(Reason::Updated),
        device: device.map(str::to_owned),
        at: None,
        version: version.to_owned(),
    };
    sync.conflicts = ["pdf", "sql"]
        .map(|slug| Conflict {
            slug: slug.to_owned(),
            local: side("here", None),
            remote: side("there", Some(OTHER)),
        })
        .to_vec();
    snapshot
}

/// Sync showing `snapshot`.
fn sync(snapshot: AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    world.rt.click("nav-sync");
    world.frame();
    world
}

/// Answers the read of History that runs.
fn read(world: &mut World, result: AppResult<SyncHistory>) {
    world.rt.update(move |s, _| answer(s, result));
    world.frame();
}

/// A change `device` made now to `skills`.
fn change(commit: &str, device: Option<&str>, skills: Vec<ChangedSkill>) -> SyncChange {
    SyncChange {
        commit: commit.to_owned(),
        at: chrono::Utc::now().timestamp().unsigned_abs(),
        device: device.map(str::to_owned),
        skills,
        choices: Vec::new(),
    }
}

fn page(changes: Vec<SyncChange>, next: Option<&str>) -> AppResult<SyncHistory> {
    Ok(SyncHistory {
        changes,
        next: next.map(str::to_owned),
    })
}

fn click(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

/// Opens the ⋯ menu and chooses its item keyed `key`.
fn choose(world: &mut World, key: &str) {
    click(world, "sync-more");
    click(world, key);
}

fn text(world: &World, key: &str) -> Option<String> {
    world.text_of(key)
}

/// Whether the field keyed `key`, or an element inside it, is as `is` says.
fn field(world: &World, key: &str, is: impl Fn(&rune::ElementInfo) -> bool) -> bool {
    let elements = world.rt.elements();
    let field = elements.iter().find(|e| e.key.as_deref() == Some(key));
    let path = field.map_or_else(|| panic!("{key} shows"), |field| field.path.as_str());
    let mut inside = elements.iter().filter(|e| e.path.starts_with(path));
    inside.any(is)
}

/// Whether the field keyed `key` reads as `name` to assistive technology.
fn labeled(world: &World, key: &str, name: &str) -> bool {
    field(world, key, |e| e.accessible_name.as_deref() == Some(name))
}

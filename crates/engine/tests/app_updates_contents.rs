//! App updates by the bundle's `Contents` (spec rules 7, 12, 13, ADR 0018): a bundle the user can
//! write, in an Applications folder they can't, as a non-administrator's `/Applications` is,
//! stages the update in application data and swaps only `Contents` at quit, writing nothing in
//! the Applications folder. The archive is the bundle's executable and nothing is signed, so
//! these run on every Unix.
#![cfg(unix)]
#![expect(
    clippy::unwrap_used,
    reason = "Test assertions report fixture and operation failures."
)]
#[path = "support/update_site.rs"]
mod update_site;

use skillbinder_engine::{Engine, Logger, QuitCause};
use skillbinder_proto::{AppUpdateState, CannotInstall};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use update_site::{Fixture, UP_TO_DATE, logged, ready, state};

const APP: &str = "SkillBinder.app";

/// Makes `folder` read-only until dropped, or returns `None` when permissions don't bind this
/// user, such as root in a container.
struct ReadOnly(PathBuf);

impl ReadOnly {
    fn new(folder: &Path) -> Option<Self> {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
        let read_only = Self(folder.to_path_buf());
        fs::File::create(folder.join(".probe"))
            .is_err()
            .then_some(read_only)
    }
}

impl Drop for ReadOnly {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn staging(fixture: &Fixture) -> PathBuf {
    fixture.data.join("app-update")
}

#[tokio::test]
async fn a_writable_bundle_in_a_read_only_applications_folder_updates_its_contents() {
    let fixture = Fixture::installed("0.1.0");
    let bundle = fixture.bundle.clone().unwrap();
    let Some(_applications) = ReadOnly::new(&fixture.applications()) else {
        return;
    };
    fixture.publish("stable", "0.2.0");
    let engine = fixture.open();
    engine.check_app_update(false).await.unwrap();
    assert_eq!(state(&engine), ready("0.2.0"));
    let staged = staging(&fixture).join(".skillbinder-update-0.2.0.app");
    let executable = fs::read_to_string(staged.join("Contents/MacOS/skillbinder")).unwrap();
    assert_eq!(executable, "build 0.2.0");
    assert_eq!(fixture.applications_names(), [APP]);
    assert_eq!(
        names(&bundle),
        ["Contents"],
        "the running bundle stays sealed"
    );

    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs::File::open(&bundle).unwrap().set_modified(past).unwrap();
    engine.request_restart().unwrap();
    engine.shutdown().await.unwrap();
    assert!(
        engine.finish_app_update(QuitCause::User).is_some(),
        "Restart opens it again"
    );
    assert_eq!(fixture.build_of(APP), "build 0.2.0");
    assert_eq!(fixture.applications_names(), [APP]);
    assert_eq!(names(&bundle), ["Contents"]);
    let modified = fs::metadata(&bundle).unwrap().modified().unwrap();
    assert!(modified > past, "Launch Services sees the bundle change");
    assert_eq!(
        names(&staging(&fixture)),
        [".skillbinder-old-0.1.0.Contents"]
    );
    let log = fixture.log();
    let located = format!(
        "located location=installed swap=contents path={}",
        logged(&bundle)
    );
    assert!(log.contains(&located), "{log}");
    assert!(log.contains("update installed version=0.2.0"), "{log}");
    drop(engine);

    let mut updated = fixture.config();
    updated.app_version = "0.2.0".parse().unwrap();
    let log = Logger::open_session(&updated).unwrap();
    let engine = Engine::open(updated, log).unwrap();
    assert_eq!(state(&engine), UP_TO_DATE);
    assert!(
        names(&staging(&fixture)).is_empty(),
        "the next launch removes the old contents"
    );
}

#[tokio::test]
async fn an_install_that_fails_halfway_keeps_the_running_version_and_offers_it_again() {
    let fixture = Fixture::installed("0.1.0");
    let bundle = fixture.bundle.clone().unwrap();
    let Some(_applications) = ReadOnly::new(&fixture.applications()) else {
        return;
    };
    fixture.publish("stable", "0.2.0");
    let engine = fixture.open();
    engine.check_app_update(false).await.unwrap();
    // The staged `Contents` can't leave its read-only bundle, so the second rename fails.
    let staged = staging(&fixture).join(".skillbinder-update-0.2.0.app");
    let Some(_staged) = ReadOnly::new(&staged) else {
        return;
    };
    engine.shutdown().await.unwrap();
    assert!(engine.finish_app_update(QuitCause::User).is_none());
    assert_eq!(fixture.build_of(APP), "build 0.1.0");
    assert_eq!(names(&bundle), ["Contents"]);
    assert_eq!(fixture.applications_names(), [APP]);
    let log = fixture.log();
    assert!(log.contains("update install failed version=0.2.0"), "{log}");
    drop(engine);

    let engine = fixture.open();
    assert_eq!(state(&engine), ready("0.2.0"), "the notice shows again");
}

#[tokio::test]
async fn a_read_only_bundle_in_a_read_only_applications_folder_is_download_only() {
    let fixture = Fixture::installed("0.1.0");
    let bundle = fixture.bundle.clone().unwrap();
    let Some(_bundle) = ReadOnly::new(&bundle) else {
        return;
    };
    let Some(_applications) = ReadOnly::new(&fixture.applications()) else {
        return;
    };
    fixture.publish("stable", "0.2.0");
    let engine = fixture.open();
    engine.check_app_update(false).await.unwrap();
    assert_eq!(
        state(&engine),
        AppUpdateState::DownloadOnly {
            version: "0.2.0".parse().unwrap(),
            notes_url: "https://example.invalid/v0.2.0".to_owned(),
            reason: CannotInstall::NotWritable,
        }
    );
    assert!(!fixture.data.join("updates").exists(), "nothing downloads");
    assert!(!staging(&fixture).exists(), "nothing stages");
    engine.shutdown().await.unwrap();
    let log = fixture.log();
    let located = format!("located location=not_writable path={}", logged(&bundle));
    assert!(log.contains(&located), "{log}");
}

#[tokio::test]
async fn an_update_staged_for_the_contents_goes_once_the_folder_is_writable() {
    let fixture = Fixture::installed("0.1.0");
    let applications = ReadOnly::new(&fixture.applications());
    if applications.is_none() {
        return;
    }
    fixture.publish("stable", "0.2.0");
    let engine = fixture.open();
    engine.check_app_update(false).await.unwrap();
    assert_eq!(state(&engine), ready("0.2.0"));
    engine.shutdown().await.unwrap();
    drop(engine);

    // The user is made an administrator: the bundle swaps as a whole from now on.
    drop(applications);
    let engine = fixture.open();
    assert_eq!(state(&engine), UP_TO_DATE);
    assert!(!staging(&fixture).exists(), "nothing is left behind");
}

#![expect(
    clippy::unwrap_used,
    reason = "Test fixture failures must abort the test."
)]

use super::*;
use std::fs;

const RUNS_FROM: &str = "/Users/me/Downloads/SkillBinder.app";

fn placement(root: &Path) -> AppPlacement {
    AppPlacement {
        bundle: None,
        executable: None,
        applications: root.join("Applications"),
        user_applications: root.join("me/Applications"),
        appimage: None,
        data_home: root.join("me/.local/share"),
    }
}

fn outside(bundle: &str, mounts: Mounts) -> Origin {
    let placement = placement(Path::new("/"));
    let staging = Path::new("/data/app-update");
    match classify(Path::new(bundle), &placement, staging, || mounts) {
        Location::OutsideApplications(original) => {
            assert_eq!(original.bundle, Path::new(bundle));
            original.origin
        }
        other => panic!("{bundle} is outside Applications, not {other:?}"),
    }
}

#[test]
fn the_bundle_holds_the_executable() {
    assert_eq!(
        bundle_of(Path::new(
            "/Applications/SkillBinder.app/Contents/MacOS/skillbinder"
        )),
        Some(PathBuf::from("/Applications/SkillBinder.app"))
    );
    for unbundled in [
        "/Users/me/SkillBinder/target/debug/skillbinder",
        "/Users/me/Odd.app/target/debug/skillbinder",
        "/skillbinder",
    ] {
        assert_eq!(bundle_of(Path::new(unbundled)), None, "{unbundled}");
    }
}

#[test]
fn a_folder_is_outside_applications() {
    for folder in [RUNS_FROM, "/Users/me/Desktop/SkillBinder.app"] {
        assert_eq!(outside(folder, Mounts::default()), Origin::Folder);
    }
    // A volume that is not a disk image, such as an external drive, is only a folder.
    assert_eq!(
        outside("/Volumes/Backup/SkillBinder.app", Mounts::default()),
        Origin::Folder
    );
}

#[test]
fn the_disk_image_is_outside_applications_and_ejects() {
    let mounts = Mounts {
        images: vec![PathBuf::from("/Volumes/SkillBinder")],
        nulls: Vec::new(),
    };
    assert_eq!(
        outside("/Volumes/SkillBinder/SkillBinder.app", mounts),
        Origin::DiskImage(PathBuf::from("/Volumes/SkillBinder"))
    );
}

#[test]
fn a_translocated_bundle_is_outside_applications_and_trashes_its_original() {
    let runs = "/private/var/folders/x/T/AppTranslocation/6E1A/d/SkillBinder.app";
    let mount = PathBuf::from("/private/var/folders/x/T/AppTranslocation/6E1A");
    for source in [RUNS_FROM, "/Users/me/Downloads"] {
        let mounts = Mounts {
            images: Vec::new(),
            nulls: vec![(PathBuf::from(source), mount.clone())],
        };
        assert_eq!(
            outside(runs, mounts),
            Origin::Translocated(Some(PathBuf::from(RUNS_FROM))),
            "mounted from {source}"
        );
    }
    assert_eq!(outside(runs, Mounts::default()), Origin::Translocated(None));
}

#[test]
fn a_bundle_anywhere_in_either_applications_folder_is_installed() {
    let root = tempfile::tempdir().unwrap();
    let placement = placement(root.path());
    let utilities = placement.applications.join("Utilities");
    for folder in [
        &placement.applications,
        &placement.user_applications,
        &utilities,
    ] {
        fs::create_dir_all(folder).unwrap();
        let bundle = folder.join("SkillBinder.app");
        let staging = root.path().join("data/app-update");
        let location = classify(&bundle, &placement, &staging, || {
            panic!("mounts are not read")
        });
        assert_eq!(location, whole(&bundle));
        assert_eq!(location.staging(), Ok(folder.as_path()));
    }
}

fn whole(unit: &Path) -> Location {
    Location::Installed(Install {
        unit: unit.to_path_buf(),
        swap: Swap::Whole,
    })
}

/// Makes `folder` read-only until dropped, or returns `None` when permissions don't bind this
/// user, such as root in a container.
#[cfg(unix)]
struct ReadOnly<'a>(&'a Path);

#[cfg(unix)]
impl<'a> ReadOnly<'a> {
    fn new(folder: &'a Path) -> Option<Self> {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
        let read_only = Self(folder);
        (!persistence::writable(folder)).then_some(read_only)
    }
}

#[cfg(unix)]
impl Drop for ReadOnly<'_> {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o755));
    }
}

#[cfg(unix)]
#[test]
fn a_writable_bundle_in_a_read_only_applications_folder_swaps_its_contents() {
    let root = tempfile::tempdir().unwrap();
    let placement = placement(root.path());
    let bundle = placement.applications.join("SkillBinder.app");
    fs::create_dir_all(bundle.join("Contents")).unwrap();
    let staging = root.path().join("data/app-update");
    let Some(_applications) = ReadOnly::new(&placement.applications) else {
        return;
    };
    let location = classify(&bundle, &placement, &staging, Mounts::default);
    assert_eq!(
        location,
        Location::Installed(Install {
            unit: bundle.clone(),
            swap: Swap::Contents {
                staging: staging.clone()
            },
        })
    );
    assert_eq!(location.staging(), Ok(staging.as_path()));
    assert!(staging.is_dir());
    let mut entries: Vec<_> = fs::read_dir(&bundle)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        ["Contents"],
        "the probe leaves nothing in the bundle"
    );
}

#[cfg(unix)]
#[test]
fn a_read_only_bundle_in_a_read_only_applications_folder_is_not_writable() {
    let root = tempfile::tempdir().unwrap();
    let placement = placement(root.path());
    let bundle = placement.applications.join("SkillBinder.app");
    fs::create_dir_all(bundle.join("Contents")).unwrap();
    let Some(_bundle) = ReadOnly::new(&bundle) else {
        return;
    };
    let Some(_applications) = ReadOnly::new(&placement.applications) else {
        return;
    };
    let staging = root.path().join("data/app-update");
    let location = classify(&bundle, &placement, &staging, Mounts::default);
    assert_eq!(location, Location::NotWritable(bundle.clone()));
    assert_eq!(location.staging(), Err(CannotInstall::NotWritable));
}

#[cfg(unix)]
#[test]
fn staging_on_another_volume_is_not_a_rename_away() {
    let root = tempfile::tempdir().unwrap();
    assert!(same_volume(root.path(), &root.path().join("..")));
    // `/dev` is its own file system on macOS and Linux.
    assert!(!same_volume(root.path(), Path::new("/dev")));
    assert!(!same_volume(root.path(), &root.path().join("missing")));
}

#[test]
fn mounts_are_read_from_hdiutil_and_mount() {
    let info = "================================================\n\
        image-path      : /Users/me/Downloads/skillbinder-0.2.0.dmg\n\
        /dev/disk8\tGUID_partition_scheme\t\n\
        /dev/disk8s1\tApple_HFS\t/Volumes/SkillBinder\n\
        /dev/disk9s1\t41504653-0000-11AA-AA11-00306543ECAC\t/Volumes/Other Image\n";
    assert_eq!(
        image_volumes(info),
        [
            PathBuf::from("/Volumes/SkillBinder"),
            PathBuf::from("/Volumes/Other Image")
        ]
    );
    let table = "/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)\n\
        /Users/me/Downloads/SkillBinder.app on /private/var/folders/x/T/AppTranslocation/6E1A (nullfs, local, nodev, nosuid, read-only, noowners, quarantine, mounted by me)\n";
    assert_eq!(
        null_mounts(table),
        [(
            PathBuf::from(RUNS_FROM),
            PathBuf::from("/private/var/folders/x/T/AppTranslocation/6E1A")
        )]
    );
}

#[test]
fn a_windows_executable_is_installed_only_beside_its_uninstaller() {
    let root = tempfile::tempdir().unwrap();
    let program = root.path().join("Programs/SkillBinder");
    fs::create_dir_all(&program).unwrap();
    let executable = program.join("skillbinder.exe");
    fs::write(&executable, "build").unwrap();
    let downloads = root.path().join("data/updates");
    let placement = AppPlacement {
        executable: Some(executable.clone()),
        ..placement(root.path())
    };
    let staging = root.path().join("data/app-update");
    assert_eq!(
        locate(&placement, &downloads, &staging),
        Location::NotInstalled
    );
    assert_eq!(
        Location::NotInstalled.staging(),
        Err(CannotInstall::NotInstalled)
    );

    fs::write(program.join(UNINSTALLER), "uninstaller").unwrap();
    let location = locate(&placement, &downloads, &staging);
    assert_eq!(
        location,
        Location::SetUp {
            executable,
            staging: downloads.clone()
        }
    );
    assert_eq!(location.staging(), Ok(downloads.as_path()));
}

#[test]
fn only_an_appimage_is_installed_on_linux() {
    let root = tempfile::tempdir().unwrap();
    let downloads = root.path().join("data/updates");
    let staging = root.path().join("data/app-update");
    assert_eq!(
        locate(&placement(root.path()), &downloads, &staging),
        Location::NotInstalled,
        "without $APPIMAGE"
    );
    let folder = root.path().join("me/Applications");
    fs::create_dir_all(&folder).unwrap();
    let appimage = folder.join("skillbinder-0.1.0-x86_64.AppImage");
    let placement = AppPlacement {
        appimage: Some(appimage.clone()),
        ..placement(root.path())
    };
    let location = locate(&placement, &downloads, &staging);
    assert_eq!(location, whole(&appimage));
    assert_eq!(location.staging(), Ok(folder.as_path()));
}

#[cfg(unix)]
#[test]
fn an_appimage_in_a_read_only_folder_is_not_writable() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("opt");
    fs::create_dir(&folder).unwrap();
    let appimage = folder.join("skillbinder-0.1.0-x86_64.AppImage");
    fs::write(&appimage, "build").unwrap();
    let Some(_folder) = ReadOnly::new(&folder) else {
        return;
    };
    let placement = AppPlacement {
        appimage: Some(appimage.clone()),
        ..placement(root.path())
    };
    let data = root.path().join("data");
    let location = locate(&placement, &data.join("updates"), &data.join("app-update"));
    assert_eq!(location, Location::NotWritable(appimage));
    assert_eq!(location.staging(), Err(CannotInstall::NotWritable));
    assert!(!data.exists(), "an AppImage never swaps by its contents");
}

#[test]
fn the_appimage_and_data_home_come_from_the_environment() {
    // Only an absolute path counts, and on Windows that needs a drive.
    let home = Path::new(if cfg!(windows) {
        r"C:\home\me"
    } else {
        "/home/me"
    });
    let appimage = home.join("Applications/skillbinder.AppImage");
    let environment = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    };
    let unset = AppPlacement::platform(home, &environment(&[("APPIMAGE", "relative")]));
    assert_eq!(unset.appimage, None);
    assert_eq!(unset.data_home, home.join(".local/share"));
    let set = AppPlacement::platform(
        home,
        &environment(&[
            ("APPIMAGE", &appimage.to_string_lossy()),
            ("XDG_DATA_HOME", &home.join("data").to_string_lossy()),
        ]),
    );
    assert_eq!(set.appimage, cfg!(target_os = "linux").then_some(appimage));
    assert_eq!(set.data_home, home.join("data"));
}

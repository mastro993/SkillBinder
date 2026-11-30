//! Where the running app sits (spec rules 7, 13, 21, 22, 23, ADR 0018, ADR 0019): on macOS, the
//! `SkillBinder.app` that holds the executable, and whether an app update can replace it, as a
//! whole in an Applications folder the user can write, or by its `Contents` in a bundle the user
//! can write; on Windows, whether the setup program installed the executable; on Linux, the
//! AppImage at `$APPIMAGE`, and whether its folder can be written.

use crate::{
    logging::{Area, Level, Logger},
    persistence,
};
use skillbinder_proto::CannotInstall;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// The uninstaller Inno Setup writes beside the program it installs.
const UNINSTALLER: &str = "unins000.exe";

/// Where the running app is and where Move to Applications puts it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppPlacement {
    /// The `.app` that holds the running executable; `None` outside a bundle, as in a
    /// development build, and off macOS.
    pub bundle: Option<PathBuf>,
    /// On Windows, the running executable, which the setup program installed when its
    /// uninstaller sits beside it; `None` elsewhere.
    pub executable: Option<PathBuf>,
    /// `/Applications`.
    pub applications: PathBuf,
    /// `~/Applications`, where Move goes when `/Applications` can't be written.
    pub user_applications: PathBuf,
    /// On Linux, the AppImage the app runs as, which its runtime names in `$APPIMAGE`; `None`
    /// elsewhere and in a build not run as an AppImage.
    pub appimage: Option<PathBuf>,
    /// `$XDG_DATA_HOME`, or `~/.local/share`, where Add to the applications menu writes.
    pub data_home: PathBuf,
}

impl AppPlacement {
    /// The running bundle, Windows executable, or AppImage, if any, the system's Applications
    /// folders, and the user's data home, read from `environment`.
    pub(crate) fn platform(home: &Path, environment: &BTreeMap<String, String>) -> Self {
        let running = |on: bool| on.then(std::env::current_exe).and_then(Result::ok);
        let absolute = |name: &str| {
            environment
                .get(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        Self {
            bundle: running(cfg!(target_os = "macos"))
                .and_then(|executable| bundle_of(&executable)),
            executable: running(cfg!(windows)),
            applications: PathBuf::from("/Applications"),
            user_applications: home.join("Applications"),
            appimage: absolute("APPIMAGE").filter(|_| cfg!(target_os = "linux")),
            data_home: absolute("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")),
        }
    }

    /// The running bundle, while it is anywhere in either Applications folder, a subfolder such
    /// as Utilities included.
    pub(crate) fn bundle_in_applications(&self) -> Option<&Path> {
        self.bundle
            .as_deref()
            .filter(|bundle| in_applications(bundle, self))
    }

    /// On Windows, the running executable, while the setup program installed it: its uninstaller
    /// sits beside it.
    pub(crate) fn set_up_executable(&self) -> Option<&Path> {
        self.executable
            .as_deref()
            .filter(|executable| executable.with_file_name(UNINSTALLER).is_file())
    }
}

fn in_applications(bundle: &Path, placement: &AppPlacement) -> bool {
    bundle.starts_with(&placement.applications) || bundle.starts_with(&placement.user_applications)
}

/// The bundle of an executable at `<name>.app/Contents/MacOS/<executable>`.
pub(crate) fn bundle_of(executable: &Path) -> Option<PathBuf> {
    let macos = executable.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app")
        .then(|| bundle.to_path_buf())
}

/// Where the running app sits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Location {
    /// No bundle holds the executable, no setup program installed it, or it doesn't run as an
    /// AppImage, so there is nothing to move or replace.
    NotInstalled,
    /// Outside both Applications folders, so the app offers to move itself there.
    OutsideApplications(Original),
    /// The bundle in an Applications folder, or the AppImage in a folder, that the user can't
    /// write.
    NotWritable(PathBuf),
    /// The bundle in an Applications folder, or the AppImage, which an app update replaces.
    Installed(Install),
    /// On Windows, the executable the setup program installed. An app update is the newer setup
    /// program, staged in `staging` in application data, which reinstalls the app at quit.
    SetUp {
        executable: PathBuf,
        staging: PathBuf,
    },
}

impl Location {
    /// The folder an app update stages in, or why none installs here (spec rule 13).
    pub(crate) fn staging(&self) -> Result<&Path, CannotInstall> {
        match self {
            Self::Installed(Install {
                unit,
                swap: Swap::Whole,
            }) => unit.parent().ok_or(CannotInstall::NotInstalled),
            Self::Installed(Install {
                swap: Swap::Contents { staging },
                ..
            })
            | Self::SetUp { staging, .. } => Ok(staging),
            Self::NotInstalled => Err(CannotInstall::NotInstalled),
            Self::OutsideApplications(_) => Err(CannotInstall::OutsideApplications),
            Self::NotWritable(_) => Err(CannotInstall::NotWritable),
        }
    }

    /// Logs where the app sits, which decides whether it can update itself.
    pub(crate) fn log(&self, log: &Logger) {
        let (class, path) = match self {
            Self::NotInstalled => ("not_installed", None),
            Self::OutsideApplications(original) => ("outside_applications", Some(&original.bundle)),
            Self::NotWritable(unit) => ("not_writable", Some(unit)),
            Self::Installed(install) => ("installed", Some(&install.unit)),
            Self::SetUp { executable, .. } => ("set_up", Some(executable)),
        };
        let mut event = log
            .event(Level::Info, Area::AppUpdate, "located")
            .field("location", class);
        if let Self::Installed(Install { swap, .. }) = self {
            event = event.field(
                "swap",
                match swap {
                    Swap::Whole => "whole",
                    Swap::Contents { .. } => "contents",
                },
            );
        }
        match path {
            Some(path) => event.path(path),
            None => event,
        };
    }
}

/// An installed bundle or AppImage, and how an app update takes its place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Install {
    /// The bundle or AppImage.
    pub(crate) unit: PathBuf,
    pub(crate) swap: Swap,
}

/// What an app update renames into place at quit (ADR 0018).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Swap {
    /// The whole bundle or AppImage, staged beside it.
    Whole,
    /// Only the bundle's `Contents`, where the user can write the bundle but not the folder
    /// holding it, as in a non-administrator's `/Applications`. The update stages in `staging`,
    /// in application data on the bundle's volume, which keeps the running bundle sealed.
    Contents { staging: PathBuf },
}

/// A bundle outside Applications, and what Move does with it once copied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Original {
    /// The bundle as it runs.
    pub(crate) bundle: PathBuf,
    pub(crate) origin: Origin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Origin {
    /// A folder such as Downloads or the Desktop; Move puts the bundle in the Trash.
    Folder,
    /// Gatekeeper runs a quarantined bundle from a read-only mount of the folder it was
    /// downloaded to. Move puts that original in the Trash, unless its mount was not found.
    Translocated(Option<PathBuf>),
    /// The mounted disk image at this volume, which Move ejects.
    DiskImage(PathBuf),
}

/// The mounts that tell where a bundle outside Applications came from.
#[derive(Debug, Default)]
pub(crate) struct Mounts {
    /// The volumes of mounted disk images.
    pub(crate) images: Vec<PathBuf>,
    /// Null mounts as `(source, mount point)`, which is how Gatekeeper translocates.
    pub(crate) nulls: Vec<(PathBuf, PathBuf)>,
}

impl Mounts {
    /// Reads them from `hdiutil info` and `mount`.
    fn read() -> Self {
        let output = |program: &str, args: &[&str]| {
            Command::new(program)
                .args(args)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|output| output.status.success())
                .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
                .unwrap_or_default()
        };
        Self {
            images: image_volumes(&output("/usr/bin/hdiutil", &["info"])),
            nulls: null_mounts(&output("/sbin/mount", &[])),
        }
    }
}

/// Finds where the running app sits, reading the mounts only for a bundle outside Applications.
/// A Windows app update stages in `downloads`, and a macOS update of a bundle's `Contents` in
/// `staging`.
pub(crate) fn locate(placement: &AppPlacement, downloads: &Path, staging: &Path) -> Location {
    match (
        &placement.bundle,
        &placement.appimage,
        placement.set_up_executable(),
    ) {
        (Some(bundle), _, _) => classify(bundle, placement, staging, Mounts::read),
        (None, Some(appimage), _) => installed(appimage, None),
        (None, None, Some(executable)) => Location::SetUp {
            executable: executable.to_path_buf(),
            staging: downloads.to_path_buf(),
        },
        (None, None, None) => Location::NotInstalled,
    }
}

/// The bundle or AppImage `unit`, installed as a whole when the folder holding it can be written,
/// which is proven by creating a file there. Otherwise a bundle, given its `staging` folder, is
/// installed by its `Contents` when the bundle itself can be written and `staging` is on its
/// volume, so the swap stays a rename.
fn installed(unit: &Path, staging: Option<&Path>) -> Location {
    let install = |swap| {
        Location::Installed(Install {
            unit: unit.to_path_buf(),
            swap,
        })
    };
    if persistence::writable(unit.parent().unwrap_or(unit)) {
        return install(Swap::Whole);
    }
    match staging {
        Some(staging)
            if persistence::writable(unit)
                && fs::create_dir_all(staging).is_ok()
                && same_volume(unit, staging) =>
        {
            install(Swap::Contents {
                staging: staging.to_path_buf(),
            })
        }
        _ => Location::NotWritable(unit.to_path_buf()),
    }
}

/// Whether `a` and `b` are on one volume, so a rename moves between them.
#[cfg(unix)]
fn same_volume(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn same_volume(_: &Path, _: &Path) -> bool {
    false
}

/// Where `bundle` sits. A bundle anywhere in either Applications folder, a subfolder such as
/// Utilities included, is [`installed`] there, staging its `Contents` in `staging` when only the
/// bundle can be written.
fn classify(
    bundle: &Path,
    placement: &AppPlacement,
    staging: &Path,
    mounts: impl FnOnce() -> Mounts,
) -> Location {
    if in_applications(bundle, placement) {
        return installed(bundle, Some(staging));
    }
    let mounts = mounts();
    let origin = if let Some(volume) = mounts.images.iter().find(|v| bundle.starts_with(v)) {
        Origin::DiskImage(volume.clone())
    } else if bundle.iter().any(|part| part == "AppTranslocation") {
        Origin::Translocated(translocated_from(bundle, &mounts.nulls))
    } else {
        Origin::Folder
    };
    Location::OutsideApplications(Original {
        bundle: bundle.to_path_buf(),
        origin,
    })
}

/// The original of a translocated `bundle`: the source of the null mount it runs under, which is
/// the bundle itself or the folder holding it.
fn translocated_from(bundle: &Path, nulls: &[(PathBuf, PathBuf)]) -> Option<PathBuf> {
    let name = bundle.file_name()?;
    let (source, _) = nulls.iter().find(|(_, mount)| bundle.starts_with(mount))?;
    Some(if source.file_name() == Some(name) {
        source.clone()
    } else {
        source.join(name)
    })
}

/// The mount points `hdiutil info` lists for its images' partitions.
fn image_volumes(info: &str) -> Vec<PathBuf> {
    info.lines()
        .filter(|line| line.starts_with("/dev/"))
        .filter_map(|line| line.split('\t').nth(2))
        .map(str::trim)
        .filter(|mount| mount.starts_with('/'))
        .map(PathBuf::from)
        .collect()
}

/// The `nullfs` mounts `mount` lists, each as `<source> on <mount point> (nullfs, …)`.
fn null_mounts(table: &str) -> Vec<(PathBuf, PathBuf)> {
    table
        .lines()
        .filter_map(|line| {
            let (mount, options) = line.rsplit_once(" (")?;
            options.starts_with("nullfs").then_some(())?;
            let (source, point) = mount.split_once(" on ")?;
            Some((PathBuf::from(source), PathBuf::from(point)))
        })
        .collect()
}

#[cfg(test)]
mod tests;

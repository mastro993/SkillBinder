use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, bail, ensure};
use skillbinder_engine::{CatalogSource, EngineConfig, GitSearch, UpdatePayload, UpdateSource};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NativeMode {
    Interactive,
    /// The smoke run; it `seed`s the home it owns, the one beside the data directory.
    Smoke {
        allow_unported: bool,
        seed: bool,
    },
    Mcp,
}

/// The engine's isolated configuration, the mode, and Rune's own flags to pass on through
/// `App::args`: `--playground [<story>]` and `--snap <path>` (ADR 0045).
pub(crate) fn parse_launch(
    args: impl IntoIterator<Item = OsString>,
) -> anyhow::Result<(EngineConfig, NativeMode, Vec<String>)> {
    let mut args = args.into_iter().peekable();
    let mut data = None;
    let mut home = None;
    let mut git = None;
    let mut catalog = None;
    let mut updates = None;
    let mut version = None;
    let mut bundle = None;
    let mut appimage = None;
    let mut mode = NativeMode::Interactive;
    let mut allow_unported = false;
    let mut playground = None;
    let mut snap = None;
    while let Some(argument) = args.next() {
        match argument.to_str() {
            Some(
                "--data-dir" | "--home" | "--git-dir" | "--catalog-dir" | "--update-dir"
                | "--app-version" | "--app-bundle" | "--appimage",
            ) => {
                let path = PathBuf::from(value(&argument, &mut args)?);
                ensure!(
                    !path.as_os_str().is_empty(),
                    "Empty value for {}",
                    argument.to_string_lossy()
                );
                let slot = match argument.to_str() {
                    Some("--data-dir") => &mut data,
                    Some("--home") => &mut home,
                    Some("--git-dir") => &mut git,
                    Some("--update-dir") => &mut updates,
                    Some("--app-version") => &mut version,
                    Some("--app-bundle") => &mut bundle,
                    Some("--appimage") => &mut appimage,
                    _ => &mut catalog,
                };
                ensure!(
                    slot.replace(path).is_none(),
                    "Duplicate {}",
                    argument.to_string_lossy()
                );
            }
            Some("--smoke-test") if mode == NativeMode::Interactive => {
                mode = NativeMode::Smoke {
                    allow_unported: false,
                    seed: false,
                }
            }
            Some("--mcp") if mode == NativeMode::Interactive => mode = NativeMode::Mcp,
            Some("--smoke-test" | "--mcp") => {
                bail!("Native test modes cannot be combined or repeated")
            }
            Some("--allow-unported") if !allow_unported => allow_unported = true,
            // Rune's `--playground [NAME]`: the story's path, when the next argument isn't a flag.
            Some("--playground") if playground.is_none() => {
                let story = args.next_if(|next| !next.to_string_lossy().starts_with("--"));
                playground = Some(story.map(utf8).transpose()?);
            }
            Some("--snap") if snap.is_none() => snap = Some(utf8(value(&argument, &mut args)?)?),
            _ => bail!(
                "Unknown native-test argument: {}",
                argument.to_string_lossy()
            ),
        }
    }
    if allow_unported && !matches!(mode, NativeMode::Smoke { .. }) {
        bail!("--allow-unported needs --smoke-test");
    }
    if let NativeMode::Smoke {
        allow_unported: unported,
        seed,
    } = &mut mode
    {
        *unported = allow_unported;
        *seed = home.is_none();
    }
    let mut rune = Vec::new();
    if let Some(story) = playground {
        rune.push("--playground".to_owned());
        rune.extend(story);
    }
    if let Some(snap) = snap {
        rune.extend(["--snap".to_owned(), snap]);
    }
    ensure!(
        rune.is_empty() || !matches!(mode, NativeMode::Smoke { .. }),
        "--playground and --snap don't combine with --smoke-test"
    );
    let data =
        data.ok_or_else(|| anyhow::anyhow!("Native test builds require an isolated --data-dir"))?;
    let platform = EngineConfig::platform()?;
    let data = resolved_path(&data)?;
    ensure!(
        data != resolved_path(&platform.data_dir)?,
        "--data-dir cannot use the platform data directory"
    );
    // Beside the data directory, not in it: the engine writes no copy inside its own storage.
    // Resolved either way, so a link there to the real home fails the check below.
    let home = resolved_path(&match home {
        Some(home) => home,
        None => beside(&data, "home")?,
    })?;
    ensure!(
        home != resolved_path(&platform.home)?,
        "--home cannot use the real home"
    );
    let mut config = EngineConfig::isolated(data, home);
    // Only this directory is searched, so a check can start without Git and add it later.
    if let Some(git) = git {
        config.git_search = GitSearch::Directory(resolved_path(&git)?);
    }
    // A fixture catalog, laid out like the CDN; renaming it takes the catalog offline.
    if let Some(catalog) = catalog {
        config.catalog = CatalogSource::Directory(resolved_path(&catalog)?);
    }
    // A fixture update site laid out like the Pages site, signed with the key in its `key.pub`;
    // renaming it takes checks offline. Its archives are a bundle's executable, unsigned.
    if let Some(updates) = updates {
        let site = resolved_path(&updates)?;
        let public_key = fs::read_to_string(site.join("key.pub"))
            .with_context(|| format!("No key.pub in {}", site.display()))?;
        config.app_update = Some(UpdateSource {
            site: CatalogSource::Directory(site),
            public_key: public_key.trim().to_owned(),
            payload: UpdatePayload::Executable,
        });
    }
    // The version checks compare against, such as a beta to see the Beta→Stable line.
    if let Some(version) = version {
        config.app_version = version
            .to_string_lossy()
            .parse()
            .context("--app-version takes X.Y.Z or X.Y.Z-beta.N")?;
    }
    // The app runs as this bundle, such as `<fixture>/Downloads/SkillBinder.app`, to see Move to
    // Applications; Move copies into the fixture's Applications folders.
    if let Some(bundle) = bundle {
        config.placement.bundle = Some(resolved_path(&bundle)?);
    }
    // The app runs as this AppImage, such as `<home>/Applications/skillbinder.AppImage`, to see
    // the applications-menu offer, which Add answers under `<home>/.local/share`.
    if let Some(appimage) = appimage {
        config.placement.appimage = Some(resolved_path(&appimage)?);
    }
    Ok((config, mode, rune))
}

/// `<path>-<suffix>`, the folder beside `path`.
fn beside(path: &Path, suffix: &str) -> anyhow::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("Invalid native test path"))?;
    let mut sibling = name.to_owned();
    sibling.push(format!("-{suffix}"));
    Ok(path.with_file_name(sibling))
}

/// The value after `flag`, which may not be another flag.
fn value(flag: &OsString, args: &mut impl Iterator<Item = OsString>) -> anyhow::Result<OsString> {
    let flag = flag.to_string_lossy();
    let value = args
        .next()
        .ok_or_else(|| anyhow::anyhow!("Missing value for {flag}"))?;
    ensure!(
        !value.to_string_lossy().starts_with("--"),
        "Missing value for {flag}"
    );
    Ok(value)
}

/// Rune reads its flags as UTF-8.
fn utf8(value: OsString) -> anyhow::Result<String> {
    value
        .into_string()
        .map_err(|value| anyhow::anyhow!("{} is not UTF-8", value.to_string_lossy()))
}

/// `path` with every link resolved, down to the deepest part that exists; a dangling link fails.
pub(super) fn resolved_path(path: &Path) -> anyhow::Result<PathBuf> {
    let absolute = std::path::absolute(path).context("Could not resolve native test path")?;
    let mut ancestor = absolute.as_path();
    let mut missing = Vec::new();
    while ancestor.symlink_metadata().is_err() {
        let name = ancestor
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("Invalid native test path"))?;
        missing.push(name.to_owned());
        ancestor = ancestor
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid native test path"))?;
    }
    let mut resolved = fs::canonicalize(ancestor).context("Could not resolve native test path")?;
    for name in missing.into_iter().rev() {
        resolved.push(name);
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<(EngineConfig, NativeMode, Vec<String>)> {
        parse_launch(args.iter().map(OsString::from))
    }

    #[test]
    fn modes_require_isolation_and_exclude_each_other() -> anyhow::Result<()> {
        let fixture = std::env::temp_dir().join("skillbinder-parser-fixture");
        let fixture = fixture.to_str().context("fixture path is not UTF-8")?;
        assert_eq!(parse(&["--data-dir", fixture])?.1, NativeMode::Interactive);
        assert_eq!(parse(&["--data-dir", fixture, "--mcp"])?.1, NativeMode::Mcp);
        assert_eq!(
            parse(&["--data-dir", fixture, "--smoke-test", "--allow-unported"])?.1,
            NativeMode::Smoke {
                allow_unported: true,
                seed: true
            }
        );
        assert_eq!(
            parse(&["--data-dir", fixture, "--home", fixture, "--smoke-test"])?.1,
            NativeMode::Smoke {
                allow_unported: false,
                seed: false
            },
            "a given home, such as a development world's, is not seeded"
        );
        assert_eq!(
            parse(&["--data-dir", fixture, "--git-dir", fixture])?
                .0
                .git_search,
            GitSearch::Directory(resolved_path(Path::new(fixture))?)
        );
        assert_eq!(
            parse(&["--data-dir", fixture])?.0.git_search,
            GitSearch::System
        );
        assert_eq!(
            parse(&["--data-dir", fixture, "--catalog-dir", fixture])?
                .0
                .catalog,
            CatalogSource::Directory(resolved_path(Path::new(fixture))?)
        );
        assert_eq!(
            parse(&["--data-dir", fixture, "--app-version", "0.1.1-beta.12"])?
                .0
                .app_version
                .to_string(),
            "0.1.1-beta.12"
        );
        assert_eq!(
            parse(&["--data-dir", fixture])?.0.home,
            resolved_path(Path::new(&format!("{fixture}-home")))?,
            "the default home is beside the data directory, outside the engine's storage"
        );
        assert_eq!(parse(&["--data-dir", fixture])?.0.app_update, None);
        assert_eq!(parse(&["--data-dir", fixture])?.0.placement.bundle, None);
        let bundle = std::env::temp_dir().join("Downloads/SkillBinder.app");
        let bundle_arg = bundle.to_str().context("bundle path is not UTF-8")?;
        assert_eq!(
            parse(&["--data-dir", fixture, "--app-bundle", bundle_arg])?
                .0
                .placement
                .bundle,
            Some(resolved_path(&bundle)?)
        );
        assert_eq!(
            parse(&["--data-dir", fixture, "--appimage", bundle_arg])?
                .0
                .placement
                .appimage,
            Some(resolved_path(&bundle)?)
        );
        for args in [
            vec![],
            vec!["--data-dir", fixture, "--app-version", "0.1"],
            vec!["--data-dir", fixture, "--update-dir", fixture],
            vec!["--mcp"],
            vec!["--smoke-test"],
            vec!["--mcp", "--smoke-test", "--data-dir", fixture],
            vec!["--mcp", "--mcp", "--data-dir", fixture],
            vec!["--allow-unported", "--data-dir", fixture],
            vec!["--mcp", "--allow-unported", "--data-dir", fixture],
            vec!["--home", fixture],
            vec!["--data-dir"],
            vec!["--data-dir", "--mcp"],
            vec!["--data-dir", fixture, "--data-dir", fixture],
            vec![
                "--data-dir",
                fixture,
                "--git-dir",
                fixture,
                "--git-dir",
                fixture,
            ],
        ] {
            assert!(parse(&args).is_err(), "accepted {args:?}");
        }
        Ok(())
    }

    #[test]
    fn passes_the_playground_and_snap_on_to_rune() -> anyhow::Result<()> {
        let fixture = std::env::temp_dir().join("skillbinder-parser-fixture");
        let fixture = fixture.to_str().context("fixture path is not UTF-8")?;
        let rune = |args: &[&str]| {
            let args = [&["--data-dir", fixture][..], args].concat();
            parse(&args).map(|(_, mode, rune)| (mode, rune))
        };
        let none = Vec::<String>::new();
        assert_eq!(rune(&[])?, (NativeMode::Interactive, none));
        assert_eq!(
            rune(&["--playground", "--mcp"])?,
            (NativeMode::Mcp, vec!["--playground".to_owned()])
        );
        assert_eq!(
            rune(&["--playground", "Tokens/Type", "--snap", "type.png"])?.1,
            ["--playground", "Tokens/Type", "--snap", "type.png"]
        );
        assert_eq!(rune(&["--snap", "app.png"])?.1, ["--snap", "app.png"]);
        for args in [
            &["--snap"][..],
            &["--snap", "--mcp"],
            &["--playground", "--playground"],
            &["--snap", "a.png", "--snap", "b.png"],
            &["--smoke-test", "--playground"],
            &["--snap", "a.png", "--smoke-test"],
        ] {
            assert!(rune(args).is_err(), "accepted {args:?}");
        }
        Ok(())
    }

    #[test]
    fn rejects_real_data_and_home_paths() -> anyhow::Result<()> {
        let platform = EngineConfig::platform()?;
        let fixture = std::env::temp_dir().join("skillbinder-parser-fixture");
        let fixture = fixture.to_str().context("fixture path is not UTF-8")?;
        assert!(
            parse(&[
                "--mcp",
                "--data-dir",
                platform
                    .data_dir
                    .to_str()
                    .context("platform data directory is not UTF-8")?
            ])
            .is_err()
        );
        assert!(
            parse(&[
                "--data-dir",
                fixture,
                "--home",
                platform
                    .home
                    .to_str()
                    .context("home directory is not UTF-8")?
            ])
            .is_err()
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_default_home_that_links_to_the_real_home() -> anyhow::Result<()> {
        let root =
            std::env::temp_dir().join(format!("skillbinder-home-link-{}", std::process::id()));
        fs::create_dir_all(&root)?;
        let link = root.join("data-home");
        std::os::unix::fs::symlink(EngineConfig::platform()?.home, &link)?;
        let data = root.join("data");
        let parsed = parse(&["--data-dir", data.to_str().context("not UTF-8")?]);
        fs::remove_file(&link)?;
        fs::remove_dir(&root)?;
        assert!(
            parsed.is_err(),
            "accepted a default home linked to the real home"
        );
        Ok(())
    }
}

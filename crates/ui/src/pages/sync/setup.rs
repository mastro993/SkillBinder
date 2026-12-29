//! Not connected's setup column (Y10): what syncs, the Remote URL and Branch fields, and
//! Connect; without Git, the same column offers Install Git and Check again.

use super::{inactive, page};
use crate::git_setup::{self, GitButton, GitFacts};
use crate::short_work;
use crate::skill_updates::GIT_NEEDED;
use crate::state::State;
use rune::{El, TextEdit, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, Field, Kit, Spinner, TextInput};
use skillbinder_design::icons::GIT_BRANCH;
use skillbinder_design::sync::{SETUP_COLUMN, SETUP_TILE, SETUP_TOP};
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::RemoteConfig;

pub(crate) const CONNECT: &str = "sync-connect";

/// The remote the column connects, as typed so far.
pub(super) struct Setup {
    url: TextEdit,
    branch: TextEdit,
    /// Connect runs.
    connecting: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            url: TextEdit::default(),
            branch: TextEdit::new("main"),
            connecting: false,
        }
    }
}

impl Setup {
    /// The column holding `remote`, to connect it again.
    pub(super) fn of(remote: &RemoteConfig) -> Self {
        Self {
            url: TextEdit::new(remote.url.as_str()),
            branch: TextEdit::new(remote.branch.as_str()),
            connecting: false,
        }
    }
}

pub(super) fn view(s: &State, setup: &Setup, k: &Kit) -> El {
    let connecting = setup.connecting;
    let url = TextInput::new(&setup.url)
        .label("Remote URL")
        .placeholder("git@github.com:you/skills.git")
        .width(None)
        .disabled(connecting)
        .on_edit_opt(|s: &mut State| page(s).map(|page| &mut page.setup.url))
        .build(k)
        .key("sync-remote-url");
    let branch = TextInput::new(&setup.branch)
        .label("Branch")
        .placeholder("Branch")
        .width(None)
        .disabled(connecting)
        .on_edit_opt(|s: &mut State| page(s).map(|page| &mut page.setup.branch))
        .build(k)
        .key("sync-remote-branch");
    let connect = match connecting {
        true => Button::new("Connect")
            .variant(ButtonVariant::Loading)
            .leading(Spinner::new().size(glyph::SM).build(k)),
        false => Button::new("Connect").variant(ButtonVariant::Submit),
    };
    let connect = connect
        .aria_disabled(inactive(s))
        .on_press(connect_remote)
        .build(k)
        .key(CONNECT);
    let line = "Connect an empty Git repository, or the one your other computer uses. Skills and \
                their records sync; presets, folders, and workspaces stay on each device.";
    column("Sync your library between computers", line, k)
        .child(Field::new().label("Remote URL").control(url).build(k))
        .child(Field::new().label("Branch").control(branch).build(k))
        .child(connect)
        .build()
}

/// The column without Git: Install Git, or Download Git where nothing installs it, and Check
/// again, which looks for Git now.
pub(super) fn needs_git(s: &State, k: &Kit) -> El {
    let install = GitFacts::of(&s.snapshot.bootstrap).actions().install;
    let get = match install {
        true => GitButton::Install,
        false => GitButton::Download,
    };
    let check = Button::new("Check again")
        .variant(ButtonVariant::Neutral)
        .on_press(|s: &mut State| s.svc.client.check_git())
        .build(k)
        .key("sync-check-git");
    let buttons = row()
        .gap(space::MD)
        .child(git_setup::button(get, true, false, k))
        .child(check);
    let line = format!("Git keeps your library the same on all your computers. {GIT_NEEDED}");
    let mut column = column("Sync needs Git", &line, k);
    if let Some(status) = git_setup::status_line(s, "sync-git-status", k) {
        column = column.child(status);
    }
    column.child(buttons).build()
}

/// Connects the remote typed; the page shows it once it is connected.
fn connect_remote(s: &mut State) {
    if inactive(s) {
        return;
    }
    let Some(page) = page(s) else {
        return;
    };
    let typed = |edit: &TextEdit| edit.text.trim().to_owned();
    let remote = RemoteConfig {
        url: typed(&page.setup.url),
        branch: typed(&page.setup.branch),
    };
    page.setup.connecting = true;
    let client = s.svc.client.clone();
    let connecting = async move { client.connect_remote(remote).await };
    short_work::run(s, connecting, |s, _| {
        if let Some(page) = self::page(s) {
            page.setup.connecting = false;
        }
    });
}

/// The setup column's git-branch tile, title, and line, then what the page puts under them.
struct Column(El);

fn column(title: &str, line: &str, k: &Kit) -> Column {
    let art = icon(&GIT_BRANCH, glyph::LG).color(k.c.text_muted);
    let tile = row()
        .size(SETUP_TILE, SETUP_TILE)
        .center()
        .radius(radius::LG)
        .fill(k.c.hover)
        .child(art.a11y_hidden());
    let title = text(title)
        .key("sync-setup-title")
        .role("heading")
        .font(style::TITLE_MD)
        .color(k.c.text_base);
    let line = text(line)
        .key("sync-setup-line")
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .wrap();
    Column(
        col()
            .key("sync-setup")
            .w_full()
            .max_w(SETUP_COLUMN)
            .items_start()
            .gap(space::LG)
            .child(tile)
            .child(title)
            .child(line),
    )
}

impl Column {
    fn child(self, child: El) -> Self {
        Self(self.0.child(child))
    }

    /// The column in the middle of the page.
    fn build(self) -> El {
        col().w_full().items_center().pt(SETUP_TOP).child(self.0)
    }
}

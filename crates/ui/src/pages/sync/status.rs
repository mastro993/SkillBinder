//! The status card (Y2): a tinted glyph tile, the state's title and line, its one next action,
//! Check now, and the ⋯ menu of the other remote actions (Y4); and the remote facts under it
//! (Y3).

use super::copy::{self, Next, Status, Tint};
use super::{inactive, synchronize, working};
use crate::dialogs::{resolve_sync, sync as dialogs};
use crate::pages::{Menu, close_menu, open_menu};
use crate::state::{State, WindowState};
use crate::toasts;
use rune::{Color, El, Icon, Tx, col, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Menu as KitMenu, MenuItem, Placement,
};
use skillbinder_design::card_list::card_list;
use skillbinder_design::icons::{self, COPY, GIT_BRANCH, GITHUB, GLOBE, LAPTOP, REFRESH, UNPLUG};
use skillbinder_design::kit::Extra;
use skillbinder_design::sync::STATUS_TILE;
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::{RemoteConfig, SyncAction, SyncState};

/// The ⋯ button, which takes the focus back from the dialogs its menu opens.
pub(crate) const MORE: &str = "sync-more";
const MAIN: &str = "sync-main";
/// Check now, and Try again in its place, so the keyboard's focus stays as a check fails.
const CHECK: &str = "sync-check";

/// The status card, while the state has one, and its ⋯ menu in `layer` while open.
pub(super) fn card(s: &State, window: &WindowState, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    let chosen = window.pages.sync.resolved(&s.snapshot);
    let status = copy::status(&s.snapshot.sync, chosen, chrono::Utc::now())?;
    let Status {
        glyph: art,
        tint,
        title,
        line,
        main,
    } = status;
    // Try again checks the remote itself, so nothing else offers to.
    let check = (main != Some(Next::Run(SyncAction::Refresh))).then(|| check_now(s, k));
    let title = text(title)
        .key("sync-title")
        .role("heading")
        .font(style::TITLE_MD)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0);
    let line = text(line.as_str())
        .key("sync-line")
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0)
        .help_when_truncated(line);
    let words = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::XXS)
        .child(title)
        .child(line);
    let actions = row()
        .gap(space::SM)
        .items_center()
        .children(main.map(|next| next_action(s, next, k)))
        .children(check)
        .child(more(s, window, k, layer));
    let content = row()
        .w_full()
        .items_center()
        .gap(space::LG)
        .padding(space::LG)
        .pl(space::XL)
        .child(tile(art, tint, k))
        .child(words)
        .child(actions);
    Some(card_list([content], k).key("sync-status"))
}

/// The state's one next action: Try again is the outline button, and every other the primary.
fn next_action(s: &State, next: Next, k: &Kit) -> El {
    let key = match next {
        Next::Run(SyncAction::Refresh) => CHECK,
        Next::Run(_) | Next::Resolve => MAIN,
    };
    let button = match next {
        Next::Run(action) if s.snapshot.syncing == Some(action) => {
            working(copy::running(action), k)
        }
        Next::Run(SyncAction::Refresh) => {
            Button::new(copy::main_label(next)).variant(ButtonVariant::Neutral)
        }
        Next::Run(_) | Next::Resolve => {
            Button::new(copy::main_label(next)).variant(ButtonVariant::Submit)
        }
    };
    button
        .aria_disabled(inactive(s))
        .on_press(move |s: &mut State| match next {
            Next::Run(action) => {
                synchronize(s, action, |_, _| {});
            }
            Next::Resolve => resolve_sync::open(s, MAIN),
        })
        .build(k)
        .key(key)
}

fn check_now(s: &State, k: &Kit) -> El {
    let button = match s.snapshot.syncing {
        Some(SyncAction::Refresh) => working(copy::running(SyncAction::Refresh), k),
        _ => Button::new("Check now")
            .variant(ButtonVariant::Neutral)
            .icon(&REFRESH),
    };
    button
        .help("Look for changes on the remote")
        .aria_disabled(inactive(s))
        .on_press(|s: &mut State| {
            synchronize(s, SyncAction::Refresh, |_, _| {});
        })
        .build(k)
        .key(CHECK)
}

/// The ⋯ button and its menu.
fn more(s: &State, window: &WindowState, k: &Kit, layer: &mut Vec<El>) -> El {
    let open = matches!(window.pages.menu, Some(Menu::Sync));
    let trigger = IconButton::new(&icons::MORE)
        .variant(IconButtonVariant::Ghost)
        .label("More sync actions")
        .help("More")
        .expanded(open)
        .aria_disabled(inactive(s))
        .on_press(|s: &mut State| open_menu(s, Menu::Sync))
        .build(k)
        .key(MORE);
    let menu = KitMenu::new("sync-menu")
        .trigger(trigger)
        .open(open)
        .placement(Placement::BottomEnd)
        .on_close(close_menu);
    match &s.snapshot.sync.remote {
        Some(remote) if open => items(menu, s, remote),
        _ => menu,
    }
    .build(k, layer)
}

/// Pull only and Push only; the remote's URL, web page, and branch, and this device's name; and
/// Disconnect… (Y4).
fn items(menu: KitMenu, s: &State, remote: &RemoteConfig) -> KitMenu {
    let state = s.snapshot.sync.state;
    let both = matches!(state, SyncState::NeedsSync | SyncState::NeedsResolve);
    let run = |key: &str, label: &str, art, action, waits: Option<&str>| {
        let able = match action {
            SyncAction::Pull => state == SyncState::NeedsPull,
            _ => state == SyncState::NeedsPush,
        };
        let item = MenuItem::new(label)
            .key(key)
            .icon(art)
            .aria_disabled(!able || inactive(s))
            .on_select(move |s: &mut State| {
                close_menu(s);
                synchronize(s, action, |_, _| {});
            });
        match waits {
            Some(why) => item.help(why),
            None => item,
        }
    };
    let here = (both || state == SyncState::NeedsPush)
        .then_some("Push or Sync first: this device has changes");
    let there = (both || state == SyncState::NeedsPull)
        .then_some("Pull or Sync first: the remote has changes");
    let url = remote.url.clone();
    let copy = MenuItem::new("Copy remote URL")
        .key("sync-copy-url")
        .icon(&COPY)
        .on_select_tx(move |s: &mut State, tx: &mut Tx| {
            close_menu(s);
            tx.copy(url.as_str());
            if let Some(window) = &mut s.window {
                toasts::show(window, "Copied the remote URL".to_owned());
            }
        });
    let mut menu = menu
        .item(run(
            "sync-pull-only",
            "Pull only",
            &icons::DOWNLOAD,
            SyncAction::Pull,
            here,
        ))
        .item(run(
            "sync-push-only",
            "Push only",
            &icons::UPLOAD,
            SyncAction::Push,
            there,
        ))
        .separator()
        .item(copy);
    if let Some(web) = remote.web_url() {
        let browse = MenuItem::new("Open in browser")
            .key("sync-open-web")
            .icon(&GLOBE);
        menu = menu.item(browse.on_select_tx(move |s: &mut State, tx: &mut Tx| {
            close_menu(s);
            let _ = tx.open_url(&web);
        }));
    }
    let branch = MenuItem::new("Change branch…")
        .key("sync-change-branch")
        .icon(&GIT_BRANCH)
        .on_select_tx(dialogs::change_branch);
    let rename = MenuItem::new("Rename this device…")
        .key("sync-rename-device")
        .icon(&LAPTOP)
        .on_select_tx(dialogs::rename_device);
    let disconnect = MenuItem::new("Disconnect…")
        .key("sync-disconnect")
        .icon(&UNPLUG)
        .danger(true)
        .on_select(dialogs::disconnect);
    menu.item(branch).item(rename).separator().item(disconnect)
}

/// The fill and ink of a glyph tinted `tint`, such as the status tile or a kind mark.
pub(super) fn tinted(tint: Tint, k: &Kit) -> (Color, Color) {
    let extra = k.ext::<Extra>();
    match tint {
        Tint::Accent => (extra.accent_soft, extra.accent_soft_foreground),
        Tint::Success => (k.c.hover, k.c.success.fg),
        Tint::Warning => (k.c.hover, k.c.warning.fg),
        Tint::Danger => (k.c.hover, k.c.danger.fg),
    }
}

/// The glyph tile, tinted by the state.
fn tile(art: &'static Icon, tint: Tint, k: &Kit) -> El {
    let (fill, ink) = tinted(tint, k);
    row()
        .size(STATUS_TILE, STATUS_TILE)
        .center()
        .radius(radius::MD)
        .fill(fill)
        .child(icon(art, glyph::LG).color(ink).a11y_hidden())
}

/// The remote's facts under the status: where it is, which branch syncs, and this device's name
/// (Y3).
pub(super) fn facts(remote: &RemoteConfig, device: &str, k: &Kit) -> El {
    let address = remote.address();
    let host = match address.starts_with("github.com/") {
        true => &GITHUB,
        false => &GLOBE,
    };
    let fact = |key: &str, art: &'static Icon, value: &str| {
        let value = text(value)
            .key(key)
            .font(style::CAPTION)
            .color(k.c.text_muted)
            .truncate()
            .shrink()
            .min_w(0.0);
        row()
            .shrink()
            .min_w(0.0)
            .gap(space::XS)
            .items_center()
            .child(icon(art, glyph::XS).color(k.c.text_muted).a11y_hidden())
            .child(value)
    };
    row()
        .key("sync-facts")
        .w_full()
        .flex_wrap()
        .gap(space::LG)
        .px(space::XXS)
        .child(fact("sync-remote", host, &address))
        .child(fact("sync-branch", &GIT_BRANCH, &remote.branch))
        .child(fact("sync-device", &LAPTOP, device))
}

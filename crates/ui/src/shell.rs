//! The window: the sidebar, and beside it the page's header over the page, with the open dialog
//! on top. Every route is matched here; one not ported to Rune yet shows a view naming its page
//! (ADR 0044).

mod sidebar;
#[cfg(test)]
mod tests;

use crate::pages::agents::skills::{UNIVERSAL, agent_name};
use crate::pages::library;
use crate::state::{Route, State, WindowState};
use crate::{dialogs, strip, toasts};
use rune::{Cx, El, ScrollSpec, col, el, row, text};
use rune_kit::{Callout, Kit, ToastRegion};
use skillbinder_design::kit::kit;
use skillbinder_design::tokens::text as style;
use skillbinder_design::{HEADER_HEIGHT, page};

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let Some(window) = &s.window else {
        return el();
    };
    let k = kit(cx.system_dark());
    let mut layer = Vec::new();
    let route = window.nav.route();
    let shown = page(s, window, route, &k, &mut layer);
    dialogs::view(s, &window.dialog, &k, &mut layer);
    layer.extend(notices(s, window, &k));
    layer.extend(top(s, window, &k));
    let column = col()
        .key("column")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .fill(k.c.page)
        .child(header(&title(s, route), &k))
        .child(
            col()
                .key("page")
                .grow(1.0)
                .w_full()
                .min_h(0.0)
                .padding(page::GUTTER)
                .scroll(ScrollSpec::default())
                .child(shown),
        );
    let body = row()
        .w_full()
        .h_full()
        .child(sidebar::view(s, route, &k))
        .child(column);
    rune_kit::root(body, layer)
}

fn page(s: &State, window: &WindowState, route: &Route, k: &Kit, layer: &mut Vec<El>) -> El {
    match route {
        Route::Library => library::view(s, &window.pages.library, k, layer),
        Route::Explore
        | Route::Skill(_)
        | Route::Workspace(_)
        | Route::Agent(_)
        | Route::Universal
        | Route::Sync
        | Route::Settings => unported(&title(s, route), k),
    }
}

/// The strip while it is up.
#[cfg(not(feature = "native-test"))]
fn top(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    window.strip.as_ref().map(|shown| strip::view(s, shown, k))
}

/// The strip while it is up, and the test controls on top: inside the strip, which hides
/// everything else from assistive technology, so a native check reaches its holds while the strip
/// blocks input.
#[cfg(feature = "native-test")]
fn top(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let controls = crate::test_controls::view(s.holds);
    Some(match &window.strip {
        Some(shown) => strip::view(s, shown, k).child(controls),
        None => controls,
    })
}

/// Why the window's last change, or the app's work in the background, did not take effect, at
/// the window's bottom-right corner until a page or a change replaces it.
/// Kit's toast region at the window's bottom-right corner: the error notice over the toast, one
/// stack, so neither covers the other.
fn notices(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let notice = error_notice(s, window, k);
    let shown: Vec<El> = notice.into_iter().chain(toasts::view(window, k)).collect();
    if shown.is_empty() {
        return None;
    }
    Some(
        shown
            .into_iter()
            .fold(ToastRegion::new(), ToastRegion::toast)
            .build(k),
    )
}

fn error_notice(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let error = window
        .error
        .as_ref()
        .or(s.snapshot.background_error.as_ref())?;
    let notice = Callout::danger()
        .title(error.message.as_str())
        .description(format!(
            "{} (Diagnostic {})",
            error.recovery, error.diagnostic_id
        ))
        .build(k)
        .key("global-error")
        .max_w(page::NOTICE_WIDTH);
    Some(notice)
}

fn unported(name: &str, k: &Kit) -> El {
    text(format!("{name} is not on this build yet."))
        .key("unported")
        .font(style::BODY_MD)
        .color(k.c.text_muted)
}

fn header(title: &str, k: &Kit) -> El {
    row()
        .key("header")
        .w_full()
        .h(HEADER_HEIGHT)
        .px(page::GUTTER)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .window_drag()
        .child(
            text(title)
                .font(style::TITLE_SM)
                .color(k.c.text_base)
                .truncate(),
        )
}

pub(crate) fn title(s: &State, route: &Route) -> String {
    let snapshot = &s.snapshot;
    match route {
        Route::Explore => "Explore".to_owned(),
        Route::Library => "Library".to_owned(),
        Route::Skill(id) => id.to_string(),
        Route::Workspace(id) => snapshot
            .workspaces
            .iter()
            .find(|workspace| &workspace.id == id)
            .map_or_else(
                || "Workspace".to_owned(),
                |workspace| workspace.name.clone(),
            ),
        Route::Agent(id) => snapshot
            .agents
            .iter()
            .find(|agent| &agent.id == id)
            .map_or_else(|| id.clone(), |agent| agent_name(agent, &snapshot.home)),
        Route::Universal => UNIVERSAL.to_owned(),
        Route::Sync => "Sync".to_owned(),
        Route::Settings => "Settings".to_owned(),
    }
}

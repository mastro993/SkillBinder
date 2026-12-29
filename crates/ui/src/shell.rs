//! The window: the sidebar, and beside it the page's header over the page, with the open dialog
//! on top. A page fills its header's title slot and actions, a toolbar that stays put, and the
//! content that scrolls under it, at most [`page::COLUMN`] wide. Every route is matched here. Until
//! onboarding finishes, it shows in place of all of them.

pub(crate) mod sidebar;
#[cfg(test)]
mod tests;

use crate::dialogs::DialogState;
use crate::pages::agents::skills::{UNIVERSAL, agent_name};
use crate::pages::{explore, library, place, plugins, settings, skill, sync};
use crate::place::Place;
use crate::state::{Route, State, WindowState};
use crate::{appearance, dialogs, notices, onboarding, strip, toasts};
use rune::{Cursor, Cx, El, ScrollSpec, col, el, row, text};
use rune_kit::{Callout, FocusRingMetrics, Kit, SplitView, ToastRegion};
use skillbinder_design::kit::kit;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_design::{HEADER_HEIGHT, page};

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let Some(window) = &s.window else {
        return el();
    };
    let k = kit(appearance::dark(s, cx.system_dark()));
    // The hand over whatever a press runs, and the arrow over a disabled control.
    cx.press_cursor(Cursor::Pointer);
    // Kit's ring around the focused controls that aren't Kit's.
    let ring = k
        .metrics
        .focus_ring
        .unwrap_or_else(|| FocusRingMetrics::kit(&k));
    cx.focus_ring(ring.width, ring.offset, k.c.border_focus);
    // Return presses a page's focused control; a dialog opens with its close button focused.
    if matches!(window.dialog, DialogState::None) {
        cx.press_on_return();
    }
    // The Windows caption buttons sit over the header's trailing end.
    let caption = cx.chrome_insets().trailing;
    let mut layer = Vec::new();
    if !s.snapshot.bootstrap.onboarding.finished {
        over(s, window, cx.window_size(), &k, &mut layer);
        return rune_kit::root(first_run(s, &k), layer);
    }
    let route = window.nav.route();
    let shown = page(s, window, route, &k, cx, &mut layer);
    let controls = sidebar::page_controls(s, &k, cx);
    let has_toolbar = shown.toolbar.is_some();
    let Page {
        title,
        actions,
        toolbar,
        body: content,
    } = shown;
    // The sidebar's menus open under the dialogs and the strip, which block them too.
    let side = sidebar::view(s, route, &k, cx, &mut layer);
    over(s, window, cx.window_size(), &k, &mut layer);
    let column = col()
        .key("column")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .fill(k.c.page)
        .child(header(s, route, (title, actions), controls, caption, &k))
        .children(
            toolbar.map(|toolbar| centered(col().key("page-toolbar").pt(page::GUTTER), toolbar)),
        )
        .child(centered(
            col()
                .key(page_key(route))
                .grow(1.0)
                .min_h(0.0)
                .pt(if has_toolbar { page::GAP } else { page::GUTTER })
                .pb(page::GUTTER)
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(space::XL),
            content,
        ));
    let body = SplitView::new(column)
        .sidebar(&s.sidebar.pane, |s: &mut State| &mut s.sidebar.pane, side)
        .titlebar(false)
        .hide_sidebar_toggle()
        .flat_main(true)
        .grip_tab_stop(true)
        .reduced_motion(cx.is_reduced_motion())
        .on_sidebar_width_change(sidebar::resized)
        .build(&k);
    rune_kit::root(body, layer)
}

/// The key of the column `route`'s page scrolls in.
pub(crate) fn page_key(route: &Route) -> String {
    format!("page-{route:?}")
}

/// What shows over the window's content: the open dialog, then the notices, then the strip.
fn over(s: &State, window: &WindowState, size: (f32, f32), k: &Kit, layer: &mut Vec<El>) {
    dialogs::view(s, &window.dialog, size, k, layer);
    layer.extend(corner(s, window, k));
    layer.extend(top(s, window, k));
}

/// Onboarding, under a bar that is only the window's own: its buttons, and what drags it.
fn first_run(s: &State, k: &Kit) -> El {
    let bar = el().key("header").w_full().h(HEADER_HEIGHT).window_drag();
    col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .child(bar)
        .child(onboarding::view(s, k))
}

/// What a page shows in the column: its header's title slot, in place of the page's name, and
/// actions, a toolbar that stays put, and the content that scrolls under it.
pub(crate) struct Page {
    pub(crate) title: Option<El>,
    pub(crate) actions: Vec<El>,
    pub(crate) toolbar: Option<El>,
    pub(crate) body: El,
}

impl Page {
    /// A page that is only its content, under its name.
    pub(crate) fn plain(body: El) -> Self {
        Self {
            title: None,
            actions: Vec::new(),
            toolbar: None,
            body,
        }
    }

    /// A page of skills until the library loads.
    pub(crate) fn loading(k: &Kit) -> Self {
        let loading = text("Loading the library…")
            .font(style::BODY_MD)
            .color(k.c.text_muted);
        Self::plain(loading)
    }
}

fn page(
    s: &State,
    window: &WindowState,
    route: &Route,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> Page {
    match route {
        Route::Explore => explore::view(s, window, k),
        Route::Library => library::view(s, window, k, cx, layer),
        Route::Skill(id) => skill::view(s, window, id, k, layer),
        Route::Plugin(id) => plugins::view(s, id, k),
        Route::PluginSkill(id, slug) => plugins::skill_view(s, id, slug, k),
        Route::Workspace(id) => place::view(s, window, &Place::Workspace(id.clone()), k, cx, layer),
        Route::Agent(id) => place::view(s, window, &Place::Agent(id.clone()), k, cx, layer),
        Route::Universal => place::view(s, window, &Place::Universal, k, cx, layer),
        Route::Settings => settings::view(s, window, k, layer),
        Route::Sync => Page::plain(sync::view(s, window, k, layer)),
    }
}

/// `content` in `frame`, a column that spans the page's and pads it by the gutter at each side,
/// at most [`page::COLUMN`] wide in its middle.
fn centered(frame: El, content: El) -> El {
    frame
        .w_full()
        .px(page::GUTTER)
        .items_center()
        .child(col().w_full().max_w(page::COLUMN).child(content))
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

/// Kit's toast region at the window's bottom-right corner: the error notice, the notices that
/// wait for an answer, then the toast, one stack, so none covers another.
fn corner(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let shown: Vec<El> = error_notice(s, window, k)
        .into_iter()
        .chain(notices::view(s, window, k))
        .chain(toasts::view(window, k))
        .collect();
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

/// Why the window's last change, or the app's work in the background, did not take effect, until
/// a page or a change replaces it.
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
        .w(page::NOTICE_WIDTH);
    Some(notice)
}

/// The page's header: while the sidebar is hidden, its toggle, Back, and Forward; then its title
/// slot, the page's name unless the page fills it, then its actions at the end, clear of the
/// `caption` buttons drawn over its trailing end.
fn header(
    s: &State,
    route: &Route,
    (slot, actions): (Option<El>, Vec<El>),
    controls: Option<(El, f32)>,
    caption: f32,
    k: &Kit,
) -> El {
    let slot = slot.unwrap_or_else(|| {
        text(title(s, route))
            .font(style::TITLE_SM)
            .color(k.c.text_base)
            .truncate()
    });
    let (controls, lead) = match controls {
        Some((controls, lead)) => (Some(controls), lead),
        None => (None, page::GUTTER),
    };
    row()
        .key("header")
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(lead)
        .pr(page::GUTTER + caption)
        .gap(page::GAP)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .window_drag()
        .children(controls)
        .child(row().grow(1.0).min_w(0.0).items_center().child(slot))
        .children(actions)
}

pub(crate) fn title(s: &State, route: &Route) -> String {
    let snapshot = &s.snapshot;
    match route {
        Route::Explore => "Explore".to_owned(),
        Route::Library => "Library".to_owned(),
        Route::Skill(id) => id.to_string(),
        Route::Plugin(id) => {
            plugins::plugin(s, id).map_or_else(|| id.to_string(), |p| p.name.clone())
        }
        Route::PluginSkill(_, slug) => slug.clone(),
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

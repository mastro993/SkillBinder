//! The gate's GPUI side: the global the window and the menu read, and running a blocking change
//! through the open window's strip or behind the gate alone.

use super::{Change, ChangeState, Gate};
use crate::native_view::{Activity, Landing, NativeView};
use gpui_kit::{AnyWindowHandle, App, Context, Entity, Global, WeakEntity, Window};
use skillbinder_client::Client;
use skillbinder_proto::{AppError, AppResult, PresetId};
use std::future::Future;

impl Global for Gate {}

impl Gate {
    /// The gate in `cx`, or an empty one before any work started.
    pub(crate) fn of(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }

    pub(crate) fn update(cx: &mut App, update: impl FnOnce(&mut Self)) {
        update(cx.default_global::<Self>());
    }
}

/// Counts a command's short change as running, or as done.
pub(crate) fn command_change(running: bool, cx: &mut App) {
    Gate::update(cx, |gate| {
        gate.commands = if running {
            gate.commands + 1
        } else {
            gate.commands.saturating_sub(1)
        };
    });
}

/// The window's view, and the window, while a window is open.
#[derive(Default)]
struct MainView(Option<(WeakEntity<NativeView>, AnyWindowHandle)>);

impl Global for MainView {}

/// The open window's view, if a window is open.
pub(crate) fn main_view(cx: &App) -> Option<Entity<NativeView>> {
    cx.try_global::<MainView>()?.0.as_ref()?.0.upgrade()
}

/// Runs `update` on the open window's view, with its window, if a window is open.
pub(crate) fn update_main_view(
    cx: &mut App,
    update: impl FnOnce(&mut NativeView, &mut Window, &mut Context<NativeView>),
) {
    let Some((view, window)) = cx.try_global::<MainView>().and_then(|main| main.0.clone()) else {
        return;
    };
    let _ = window.update(cx, |_, window, cx| {
        view.update(cx, |view, cx| update(view, window, cx))
    });
}

/// Records `view` as the open window's, shown in `window`.
pub(crate) fn opened(view: WeakEntity<NativeView>, window: AnyWindowHandle, cx: &mut App) {
    cx.set_global(MainView(Some((view, window))));
}

/// The main window closed: its short work no longer blocks, nor does a change that has returned,
/// whose strip it was showing. A change still running stays until it returns.
pub fn main_window_closed(cx: &mut App) {
    cx.set_global(MainView(None));
    Gate::update(cx, |gate| {
        gate.busy = false;
        if gate.running().is_none() {
            gate.change = None;
        }
    });
}

/// Runs `operation`, a blocking change started outside the window, as the window would start it:
/// with a window open through its strip, `preset` showing active at once when the change
/// activates one, otherwise behind the gate alone. Refused, and `operation` dropped, while
/// anything blocks a change.
pub(crate) fn block<F>(
    client: &Client,
    activity: Activity,
    preset: Option<PresetId>,
    operation: F,
    cx: &mut App,
) where
    F: Future<Output = AppResult<Landing>> + Send + 'static,
{
    if let Some(view) = main_view(cx) {
        view.update(cx, |view, cx| {
            view.block_change(activity, preset, operation, cx);
        });
    } else if !Gate::of(cx).blocked(&client.snapshot()) {
        start_change(client, activity, operation, cx);
    }
}

/// Runs `operation`, a blocking change, on the client's runtime, blocking new changes until it
/// returns, or with a window open until its strip ends.
pub(crate) fn start_change<F>(client: &Client, activity: Activity, operation: F, cx: &mut App)
where
    F: Future<Output = AppResult<Landing>> + Send + 'static,
{
    Gate::update(cx, |gate| {
        gate.change = Some(Change {
            activity,
            state: ChangeState::Running,
        });
    });
    let handle = client.runtime().spawn(operation);
    cx.spawn(async move |cx| {
        let result = handle.await.unwrap_or_else(|_| Err(AppError::storage()));
        cx.update(|cx| returned(result, cx));
    })
    .detach();
}

/// With a window open, its strip ends from the result; otherwise nothing shows it, and new
/// changes are taken again at once.
fn returned(result: AppResult<Landing>, cx: &mut App) {
    let open = main_view(cx).is_some();
    Gate::update(cx, |gate| match (&mut gate.change, open) {
        (Some(change), true) => {
            change.state = match result {
                Ok(landing) => ChangeState::Landed(landing),
                Err(error) => ChangeState::Refused(error),
            };
        }
        _ => gate.change = None,
    });
}

#[cfg(test)]
mod tests {
    use super::super::tests::gate;
    use super::{ChangeState, Gate, main_window_closed, returned};
    use crate::native_view::Landing;
    use crate::native_view::fixture::Fixture;
    use gpui_kit::TestAppContext;

    /// The state of the gate's change in `cx`, by name.
    fn state(cx: &mut TestAppContext) -> Option<&'static str> {
        cx.update(|cx| {
            Gate::of(cx).change.map(|change| match change.state {
                ChangeState::Running => "running",
                ChangeState::Landed(_) => "landed",
                ChangeState::Refused(_) => "refused",
            })
        })
    }

    #[gpui_kit::test]
    fn with_no_window_a_change_unblocks_as_it_returns(cx: &mut TestAppContext) {
        for result in [
            Ok(Landing::default()),
            Err(skillbinder_proto::AppError::storage()),
        ] {
            cx.update(|cx| cx.set_global(gate(Some(ChangeState::Running), false)));
            cx.update(|cx| returned(result, cx));
            assert_eq!(state(cx), None);
        }
    }

    #[gpui_kit::test]
    fn closing_the_window_keeps_only_a_running_change(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(gate(Some(ChangeState::Running), true)));
        cx.update(main_window_closed);
        assert_eq!(state(cx), Some("running"));
        assert!(!cx.update(|cx| Gate::of(cx).busy));
        for done in [
            ChangeState::Landed(Landing::default()),
            ChangeState::Refused(skillbinder_proto::AppError::storage()),
        ] {
            cx.update(|cx| cx.set_global(gate(Some(done), false)));
            cx.update(main_window_closed);
            let idle = Fixture::new().build();
            assert!(!cx.update(|cx| Gate::of(cx).blocked(&idle)));
        }
    }
}

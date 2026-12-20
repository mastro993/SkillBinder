use super::{held, replace_copies};
use crate::activity::Activity;
use crate::snapshot_query::fixture::id;
use crate::state::{Change, State, Ui};
use crate::testing::World;
use rune::Runtime;
use skillbinder_client::Client;
use skillbinder_proto::command_line::{CommandError, ErrorCode};
use skillbinder_proto::{AppError, CopyState, ManagedCopy};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

type Work = Pin<Box<dyn Future<Output = Result<(), CommandError>> + Send>>;
type Ended = Arc<Mutex<Option<Result<(), ErrorCode>>>>;

/// Runs `work` on the client's runtime while the gate holds `change`, and returns how it ended.
fn under(
    change: Change,
    work: impl FnOnce(Client, Ui) -> Work + Send + 'static,
) -> Result<(), ErrorCode> {
    let mut world = World::live();
    world.rt.update(move |s, _| s.gate.change = Some(change));
    world.frame();
    let client = world.rt.state.svc.client.clone();
    let ui = Ui::new(world.rt.state.svc.app.clone());
    let ended: Ended = Arc::default();
    let end = Arc::clone(&ended);
    let work = work(client.clone(), ui);
    client.runtime().spawn(async move {
        let result = work.await.map_err(|error| error.code);
        *end.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
    });
    let done = Arc::clone(&ended);
    world.until("the work ends", move |_: &Runtime<State>| {
        done.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    });
    let ended = ended.lock().unwrap_or_else(PoisonError::into_inner).take();
    ended.unwrap_or(Err(ErrorCode::Unavailable))
}

/// Replaces a copy that is nowhere: the engine, not the gate, ends it.
fn replace(client: Client, ui: Ui) -> Work {
    Box::pin(async move {
        let mut pending = vec![ManagedCopy {
            skill: id("pdf"),
            directory: "/nowhere/skills".into(),
            state: CopyState::Conflict,
        }];
        replace_copies(&mut pending, &client, &ui).await
    })
}

fn short(client: Client, ui: Ui) -> Work {
    Box::pin(async move { held(&client, &ui, async { Ok::<(), AppError>(()) }).await })
}

#[test]
fn the_commands_replacements_of_its_own_copies_wait_only_on_work_started_since() {
    let reached = under(Change::Showing, replace);
    assert_ne!(
        reached,
        Err(ErrorCode::Busy),
        "the Done pill lets them through"
    );
    let switching = Change::Running(Activity::Switching {
        preset: "Review".into(),
    });
    assert_eq!(under(switching, replace), Err(ErrorCode::Busy));
    assert_eq!(
        under(Change::Showing, short),
        Err(ErrorCode::Busy),
        "other short changes wait for the strip to end"
    );
}

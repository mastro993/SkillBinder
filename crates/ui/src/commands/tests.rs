use super::needs_setup;
use crate::testing::World;
use skillbinder_proto::command_line::{Change, Consent, ErrorCode, Find, Query, Reply, Request};
use std::sync::{Arc, Mutex, PoisonError};

#[test]
fn only_status_answers_before_onboarding_finishes() {
    assert!(!needs_setup(&Request::Status));
    assert!(!needs_setup(&Request::Open));
    assert!(!needs_setup(&Request::Hold));
    assert!(needs_setup(&Request::Read {
        query: Query::Presets
    }));
    assert!(needs_setup(&Request::Find { find: Find::Scan }));
    assert!(needs_setup(&Request::Change {
        change: Change::RetryCopies,
        consent: Consent::default(),
    }));
}

#[test]
fn of_two_changes_sent_at_once_one_runs_and_the_other_is_refused() {
    let mut world = World::live();
    let connection = world.commands.connect();
    let ended = Arc::new(Mutex::new(Vec::new()));
    for name in ["Docs", "Specs"] {
        let change = Change::CreateFolder { name: name.into() };
        let consent = Consent::default();
        let session = connection.run(Request::Change { change, consent });
        let ended = Arc::clone(&ended);
        world.block_on(async move {
            tokio::spawn(async move {
                while let Some(reply) = session.reply().await {
                    if let Reply::Outcome(outcome) = reply {
                        let mut ended = ended.lock().unwrap_or_else(PoisonError::into_inner);
                        ended.push(outcome.map(drop).map_err(|failure| failure.error.code));
                    }
                }
            });
        });
    }
    let both = Arc::clone(&ended);
    world.until("both changes end", move |_| {
        both.lock().unwrap_or_else(PoisonError::into_inner).len() == 2
    });
    let mut ended = ended.lock().unwrap_or_else(PoisonError::into_inner).clone();
    ended.sort_by_key(Result::is_err);
    assert_eq!(ended, [Ok(()), Err(ErrorCode::Busy)]);
}

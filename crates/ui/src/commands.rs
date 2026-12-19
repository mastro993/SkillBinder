//! Requests from the `skillbinder` command (ADR 0022). The app's command server hands each one to
//! the app's state on the UI thread, and relays its replies and the user's answers. A command
//! keeps the app running while it is connected or its change runs, so an app started for it with
//! no window quits once the last one ends.

mod consent;
mod explore;
mod import;
mod plan;
mod reads;
mod repositories;
mod resolve;
mod run;
mod sync;
#[cfg(test)]
mod testing;
mod updates;

use crate::state::{State, Ui};
use rune::AppHandle;
use skillbinder_proto::command_line::{
    CommandError, Failure, Find, Output, Progress, Question, Reply, Request,
};

/// Where the command server sends requests. Each connected command holds a [`Connection`].
#[derive(Clone)]
pub struct Commands(Ui);

impl Commands {
    /// Takes requests for the app `app`; `Open` shows its window.
    pub fn new(app: AppHandle<State>) -> Self {
        Self(Ui::new(app))
    }

    /// Counts a command as connected until the connection drops.
    pub fn connect(&self) -> Connection {
        Connection::new(self.0.clone())
    }
}

/// A connected command.
pub struct Connection(Ui);

impl Connection {
    fn new(ui: Ui) -> Self {
        ui.send(|s| s.connected += 1);
        Self(ui)
    }

    /// Runs `request` as the window would. The request counts as connected until it ends, even
    /// should the command stop waiting for it.
    pub fn run(&self, request: Request) -> Session {
        let (replies, replied) = async_channel::unbounded();
        let (answer, answers) = async_channel::unbounded();
        let peer = Peer { replies, answers };
        let running = Connection::new(self.0.clone());
        self.0.send(move |s| dispatch(request, peer, running, s));
        Session { replied, answer }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.0.send(|s| {
            s.connected = s.connected.saturating_sub(1);
            s.quit_if_unseen();
        });
    }
}

/// A running request, as the command server relays it.
pub struct Session {
    replied: async_channel::Receiver<Reply>,
    answer: async_channel::Sender<bool>,
}

impl Session {
    /// The next reply, or `None` once the request ended; a request such as `Open` ends with none.
    pub async fn reply(&self) -> Option<Reply> {
        self.replied.recv().await.ok()
    }

    /// The user's answer to the last [`Reply::Ask`]; no answer counts as no.
    pub fn answer(&self, yes: bool) {
        let _ = self.answer.try_send(yes);
    }
}

/// The command's end of a running request, as the dispatch sees it.
#[derive(Clone)]
struct Peer {
    replies: async_channel::Sender<Reply>,
    answers: async_channel::Receiver<bool>,
}

impl Peer {
    fn progress(&self, progress: Progress) {
        let _ = self.replies.try_send(Reply::Progress(progress));
    }

    /// Asks the user `prompt`; a command gone counts as no.
    async fn ask(&self, prompt: String) -> bool {
        let question = Reply::Ask(Question { prompt });
        self.replies.try_send(question).is_ok() && self.answers.recv().await.unwrap_or(false)
    }

    fn finish(&self, outcome: Result<Output, Failure>) {
        let _ = self.replies.try_send(Reply::Outcome(outcome));
    }
}

/// Answers `request` to `peer`; `running` keeps the app up until it ends.
fn dispatch(request: Request, peer: Peer, running: Connection, s: &mut State) {
    let client = s.svc.client.clone();
    let snapshot = client.snapshot();
    if needs_setup(&request) && !snapshot.bootstrap.onboarding.finished {
        return peer.finish(Err(CommandError::setup().into()));
    }
    match request {
        Request::Status => peer.finish(Ok(Output::Status(reads::status(&snapshot, &s.gate)))),
        Request::Open => s.open_window(),
        // The command server holds the connection itself; there is nothing to run.
        Request::Hold => {}
        Request::Read { query } => {
            peer.finish(reads::answer(&query, &snapshot).map_err(Failure::from));
        }
        Request::Find { find } => {
            let runtime = client.runtime();
            runtime.spawn(async move {
                let found = match find {
                    Find::Scan => import::scan(&client).await.map_err(Failure::from),
                    Find::Search { query } => explore::search(&client, &query)
                        .await
                        .map_err(Failure::from),
                    Find::Check => updates::check(&client).await.map_err(Failure::from),
                    Find::Diff { skills } => updates::diff(&client, &skills).await,
                    Find::History { before, limit } => sync::history(&client, before, limit)
                        .await
                        .map_err(Failure::from),
                };
                peer.finish(found);
                drop(running);
            });
        }
        Request::Change { change, consent } => {
            let planned = match run::refusal(&s.gate, &snapshot) {
                Some(refusal) => Err(refusal),
                None => plan::plan(&change, &snapshot),
            };
            let plan = match planned {
                Ok(plan) => plan,
                Err(error) => return peer.finish(Err(error.into())),
            };
            let ui = Ui::new(s.svc.app.clone());
            let runtime = client.runtime();
            runtime.spawn(async move {
                let outcome = run::run(plan, consent, &peer, &client, &ui).await;
                peer.finish(outcome);
                drop(running);
            });
        }
    }
}

/// Every command but `status` waits for onboarding to finish (spec rule 4).
fn needs_setup(request: &Request) -> bool {
    match request {
        Request::Status | Request::Open | Request::Hold => false,
        Request::Read { .. } | Request::Find { .. } | Request::Change { .. } => true,
    }
}

#[cfg(test)]
mod tests;

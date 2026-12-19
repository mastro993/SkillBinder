//! One module per page: its state, view, handlers, and the queries only it reads. A page not on
//! this branch yet keeps only the queries other code reads, until it is ported (ADR 0044).

pub(crate) mod agents;
pub(crate) mod explore;
pub(crate) mod import;
pub(crate) mod library;
pub(crate) mod sync;
pub(crate) mod workspace;

/// Each page's own state in the window.
#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) library: library::LibraryPage,
}

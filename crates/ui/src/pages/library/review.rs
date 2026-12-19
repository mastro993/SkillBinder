//! The copies that wait for the user, whichever change left them, as the Done pill counts them.

use skillbinder_proto::AppSnapshot;

/// How many copies in `snapshot` wait for the user, as the Done pill counts them.
pub(crate) fn waiting_copies(snapshot: &AppSnapshot) -> usize {
    snapshot.library.as_ref().map_or(0, |library| {
        library
            .copies
            .iter()
            .filter(|copy| copy.state.needs_attention())
            .count()
    })
}

#[cfg(test)]
mod tests;

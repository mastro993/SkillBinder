use skillbinder_proto::AppSnapshot;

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

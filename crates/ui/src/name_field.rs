//! An inline field naming something in place of it: a folder's tab while it is added or renamed,
//! and a preset's or workspace's sidebar row. Whatever opens it focuses it by its key. Enter saves the name;
//! Escape or leaving the field cancels. Saving an empty name is the caller's to refuse. Escape
//! hands keyboard focus back to what the field names and brings it into view; a save that closes
//! the field does the same.

use rune::{El, Key, TextEdit, Tx};
use rune_kit::{Kit, TextInput};

/// What a name field reads and does.
pub(crate) struct NameField<S: 'static> {
    pub key: String,
    /// Its accessible name.
    pub label: &'static str,
    pub width: f32,
    /// Where its text lives while it shows.
    pub edit: fn(&mut S) -> Option<&mut TextEdit>,
    /// Enter: save the name.
    pub save: fn(&mut S, &mut Tx),
    /// Escape, or focus leaving it: end the edit without saving.
    pub cancel: fn(&mut S),
    /// The key that takes keyboard focus back when Escape cancels.
    pub returns_to: String,
}

impl<S: 'static> NameField<S> {
    /// The field showing `text`, borderless on the `fill` of what it names.
    pub(crate) fn build(self, text: &TextEdit, k: &Kit) -> El {
        let Self {
            key,
            label,
            width,
            edit,
            save,
            cancel,
            returns_to,
        } = self;
        TextInput::new(text)
            .label(label)
            .plain()
            .width(Some(width))
            .on_edit_opt(edit)
            .on_submit(save)
            .on_blur(move |s: &mut S, _: &mut Tx| cancel(s))
            .on_key(move |s: &mut S, event: &rune::KeyEvent, tx: &mut Tx| {
                let escape = event.key == Key::Escape;
                if escape {
                    cancel(s);
                    tx.focus(&returns_to, true);
                    tx.scroll_into_view(returns_to.clone());
                }
                escape
            })
            .build(k)
            .key(key)
    }
}

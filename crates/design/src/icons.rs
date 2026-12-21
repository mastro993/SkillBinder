//! The app's retained Hugeicons artwork as Rune icons (AGENTS.md): each one a static named after
//! its file in `assets/hugeicons`, so an icon the assets lack fails to compile instead of drawing
//! other artwork.

use rune::Icon;

macro_rules! hugeicon {
    ($(#[$doc:meta])* $name:ident, $file:literal) => {
        $(#[$doc])*
        pub static $name: Icon = Icon::svg(
            $file,
            include_str!(concat!("../../../assets/hugeicons/", $file, ".svg")),
        );
    };
}

hugeicon!(
    /// A check mark: a checked control, and a settled row.
    TICK,
    "Tick02Icon"
);
hugeicon!(
    /// A check mark in a circle: a change done.
    CHECK_CIRCLE,
    "CheckmarkCircle02Icon"
);
hugeicon!(
    /// An exclamation mark in a circle: something waits for the user.
    ALERT_CIRCLE,
    "AlertCircleIcon"
);
hugeicon!(
    /// A chevron down: a menu that opens, and an open disclosure.
    ARROW_DOWN,
    "ArrowDown01Icon"
);
hugeicon!(
    /// A chevron up.
    ARROW_UP,
    "ArrowUp01Icon"
);
hugeicon!(
    /// A chevron right: a closed disclosure.
    ARROW_RIGHT,
    "ArrowRight01Icon"
);
hugeicon!(
    /// A cross: close, and clear.
    CANCEL,
    "Cancel01Icon"
);
hugeicon!(
    /// Two sheets: copy.
    COPY,
    "Copy01Icon"
);
hugeicon!(
    /// A magnifying glass: search.
    SEARCH,
    "Search01Icon"
);
hugeicon!(
    /// A padlock.
    LOCK,
    "SquareLock02Icon"
);
hugeicon!(
    /// A dash: a mixed checkbox.
    MINUS,
    "MinusSignIcon"
);

hugeicon!(
    /// A circled arrow up: an update available, and Update all.
    UPLOAD_CIRCLE,
    "UploadCircle01Icon"
);
hugeicon!(
    /// Lines: the list view.
    LIST_VIEW,
    "ListViewIcon"
);
hugeicon!(
    /// Four squares: the grid view.
    GRID_VIEW,
    "GridViewIcon"
);
hugeicon!(
    /// A folder: a library folder, and Move to folder.
    FOLDER,
    "Folder01Icon"
);
hugeicon!(
    /// A folder with a magnifying glass: Scan for skills.
    FOLDER_SEARCH,
    "FolderSearchIcon"
);
hugeicon!(
    /// A plus: add, and turn on.
    PLUS,
    "PlusSignIcon"
);
hugeicon!(
    /// Stacked layers: Universal.
    LAYERS,
    "Layers01Icon"
);
hugeicon!(
    /// A terminal in a square: an agent with no logo of its own.
    SQUARE_TERMINAL,
    "SquareTerminalIcon"
);
hugeicon!(
    /// A folder of code: a workspace, and several workspaces.
    CODE_FOLDER,
    "CodeFolderIcon"
);
hugeicon!(
    /// A robot: your agents, as a place found skills are in.
    ROBOT,
    "Robot01Icon"
);
hugeicon!(
    /// A pencil: rename.
    PENCIL_EDIT,
    "PencilEdit02Icon"
);
hugeicon!(
    /// A bin: delete.
    DELETE,
    "Delete02Icon"
);
hugeicon!(
    /// Circling arrows: check for updates, and a check that runs.
    REFRESH,
    "Refresh04Icon"
);

#[cfg(test)]
mod tests {
    use super::{ALERT_CIRCLE, CHECK_CIRCLE, TICK};

    #[test]
    fn each_icon_is_its_hugeicons_file() {
        for (icon, file) in [
            (&TICK, "Tick02Icon"),
            (&CHECK_CIRCLE, "CheckmarkCircle02Icon"),
            (&ALERT_CIRCLE, "AlertCircleIcon"),
        ] {
            assert_eq!(icon.name, file);
            assert!(icon.view_box().is_some(), "{file} has no view box");
        }
    }
}

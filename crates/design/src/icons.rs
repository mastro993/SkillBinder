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
    /// GitHub's mark: a skill repository.
    GITHUB,
    "GithubIcon"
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
    /// A robot: your agents, as a place found skills are in or read a skill twice.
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
hugeicon!(
    /// A bold check mark: the active preset.
    CHECK_BOLD,
    "Tick02Icon-stroke-2"
);
hugeicon!(
    /// Two books: clone a preset.
    BOOK_COPY,
    "BookCopyIcon"
);
hugeicon!(
    /// A paint board: a preset's or workspace's color.
    PAINT_BOARD,
    "PaintBoardIcon"
);
hugeicon!(
    /// A picture: an image, and a workspace's image icon.
    IMAGE,
    "Image01Icon"
);
hugeicon!(
    /// A chevron left: go back.
    ARROW_LEFT,
    "ArrowLeft01Icon"
);
hugeicon!(
    /// A window with its sidebar: hide the sidebar.
    PANEL_LEFT_CLOSE,
    "LayoutLeftIcon"
);
hugeicon!(
    /// A window with its sidebar folded: show the sidebar.
    PANEL_LEFT_OPEN,
    "LayoutAlignLeftIcon"
);
hugeicon!(
    /// A compass: Explore.
    COMPASS,
    "Compass01Icon"
);
hugeicon!(
    /// Books on a shelf: Library.
    LIBRARIES,
    "LibrariesIcon"
);
hugeicon!(
    /// An arrow into a tray: Import found….
    IMPORT,
    "ImportIcon"
);
hugeicon!(
    /// A branching line: Sync.
    GIT_BRANCH,
    "GitBranchIcon"
);
hugeicon!(
    /// A gear: Settings.
    SETTINGS,
    "Settings01Icon"
);
hugeicon!(
    /// A preset glyph: a star.
    STAR,
    "StarIcon"
);
hugeicon!(
    /// A preset glyph: a heart.
    HEART,
    "FavouriteIcon"
);
hugeicon!(
    /// A preset glyph: a bookmark.
    BOOKMARK,
    "Bookmark02Icon"
);
hugeicon!(
    /// A preset glyph: a flag.
    FLAG,
    "Flag02Icon"
);
hugeicon!(
    /// A preset glyph: a tag.
    TAG,
    "Tag01Icon"
);
hugeicon!(
    /// A preset glyph: a target.
    TARGET,
    "Target01Icon"
);
hugeicon!(
    /// A preset glyph: a flame.
    FIRE,
    "FireIcon"
);
hugeicon!(
    /// A preset glyph: a rocket.
    ROCKET,
    "Rocket01Icon"
);
hugeicon!(
    /// A preset glyph: a globe.
    GLOBE,
    "Globe02Icon"
);
hugeicon!(
    /// A preset glyph: code.
    SOURCE_CODE,
    "SourceCodeIcon"
);
hugeicon!(
    /// A preset glyph: a terminal.
    COMMAND_LINE,
    "CommandLineIcon"
);
hugeicon!(
    /// A preset glyph: a bug.
    BUG,
    "Bug01Icon"
);
hugeicon!(
    /// A preset glyph: a database.
    DATABASE,
    "Database01Icon"
);
hugeicon!(
    /// A preset glyph: a server.
    SERVER,
    "ServerStack01Icon"
);
hugeicon!(
    /// A preset glyph: a cloud.
    CLOUD,
    "CloudIcon"
);
hugeicon!(
    /// A preset glyph: an API.
    API,
    "ApiIcon"
);
hugeicon!(
    /// A preset glyph: a chip.
    CHIP,
    "ChipIcon"
);
hugeicon!(
    /// A preset glyph: a package.
    PACKAGE,
    "PackageIcon"
);
hugeicon!(
    /// A puzzle piece: a preset glyph, and a plugin.
    PUZZLE,
    "PuzzleIcon"
);
hugeicon!(
    /// A preset glyph: a wrench.
    WRENCH,
    "Wrench01Icon"
);
hugeicon!(
    /// A preset glyph: a shield.
    SHIELD,
    "Shield01Icon"
);
hugeicon!(
    /// A preset glyph: sparkles.
    SPARKLES,
    "SparklesIcon"
);
hugeicon!(
    /// A preset glyph: a brain.
    BRAIN,
    "AiBrain01Icon"
);
hugeicon!(
    /// A preset glyph: a magic wand.
    MAGIC_WAND,
    "MagicWand01Icon"
);
hugeicon!(
    /// A preset glyph: a light bulb.
    IDEA,
    "Idea01Icon"
);
hugeicon!(
    /// A preset glyph: a book.
    BOOK,
    "Book02Icon"
);
hugeicon!(
    /// A preset glyph: a note.
    NOTE,
    "Note01Icon"
);
hugeicon!(
    /// A preset glyph: a quill.
    QUILL,
    "QuillWrite01Icon"
);
hugeicon!(
    /// A preset glyph: translation.
    TRANSLATE,
    "TranslateIcon"
);
hugeicon!(
    /// A preset glyph: a brush.
    BRUSH,
    "PaintBrush01Icon"
);
hugeicon!(
    /// A preset glyph: a video camera.
    VIDEO,
    "Video01Icon"
);
hugeicon!(
    /// A preset glyph: a music note.
    MUSIC,
    "MusicNote01Icon"
);
hugeicon!(
    /// A preset glyph: a chart.
    CHART,
    "Analytics01Icon"
);
hugeicon!(
    /// A preset glyph: a calendar.
    CALENDAR,
    "Calendar03Icon"
);
hugeicon!(
    /// A preset glyph: a chat bubble.
    CHAT,
    "BubbleChatIcon"
);
hugeicon!(
    /// A preset glyph: people.
    PEOPLE,
    "UserGroupIcon"
);
hugeicon!(
    /// A preset glyph: a briefcase.
    BRIEFCASE,
    "Briefcase01Icon"
);
hugeicon!(
    /// A sun: the light theme.
    SUN,
    "Sun03Icon"
);
hugeicon!(
    /// A moon: the dark theme.
    MOON,
    "Moon02Icon"
);
hugeicon!(
    /// Two arrows in a circle: Settings' Updates section.
    UPDATES,
    "Refresh03Icon"
);
hugeicon!(
    /// A clock: a change made before device names.
    CLOCK,
    "Clock01Icon"
);
hugeicon!(
    /// A laptop: a device that syncs the library.
    LAPTOP,
    "LaptopIcon"
);
hugeicon!(
    /// An arrow turning back: Discard, and Restore.
    UNDO,
    "ArrowTurnBackwardIcon"
);
hugeicon!(
    /// Three dots: more actions.
    MORE,
    "MoreHorizontalIcon"
);
hugeicon!(
    /// Two branches joined: changes on both sides, and a merge's choice.
    GIT_MERGE,
    "GitMergeIcon"
);
hugeicon!(
    /// Two branches that clash: a skill changed on both sides.
    GIT_MERGE_CONFLICT,
    "GitMergeConflictIcon"
);
hugeicon!(
    /// An arrow down to a line: changes to pull.
    DOWNLOAD,
    "Download01Icon"
);
hugeicon!(
    /// An arrow up from a line: changes to push.
    UPLOAD,
    "Upload01Icon"
);
hugeicon!(
    /// A plug pulled out: Disconnect.
    UNPLUG,
    "UnplugIcon"
);

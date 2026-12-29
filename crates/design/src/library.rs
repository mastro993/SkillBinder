//! Library metrics in points, on the shared scales.

use crate::tokens::space;

/// Height of the toolbar row: the medium control height, which its search field, segmented
/// filters, and Updates chip take.
pub const TOOLBAR_HEIGHT: f32 = space::CONTROL_MD;
/// Shortest a list row is drawn.
pub const ROW_MIN_HEIGHT: f32 = space::LIST_ROW;
/// Horizontal padding inside a list row.
pub const ROW_PADDING_X: f32 = space::LG;
/// Vertical padding inside a list row.
pub const ROW_PADDING_Y: f32 = space::MD;
/// Space between a row's text and its end.
pub const ROW_GAP: f32 = space::LG;
/// How far a row's divider is inset from the card's edges, so it starts at the name.
pub const DIVIDER_INSET: f32 = ROW_PADDING_X;
/// Padding inside a grid tile.
pub const TILE_PADDING: f32 = space::LG;
/// Space between a tile's lines.
pub const TILE_GAP: f32 = space::XS;
/// Shortest a grid tile is drawn.
pub const TILE_MIN_HEIGHT: f32 = 116.0;
/// Narrowest a grid column is drawn.
pub const GRID_MIN: f32 = 180.0;
/// Space between grid tiles.
pub const GRID_GAP: f32 = space::LG;
/// Below this width a list hides folder tags and counts a skill's workspaces in one chip.
pub const NARROW_LIST: f32 = 440.0;
/// Below this content width a skill list's toolbar folds its segments into one menu button: the
/// widest toolbar, a place page's, measured with its narrowest search, its four segments, the
/// Updates chip, and List and Grid (683), with room for longer counts.
pub const FOLD_SEGMENTS: f32 = 740.0;
/// Below this width a grid tile counts a skill's workspaces in one chip.
pub const NARROW_TILE: f32 = 200.0;
/// Narrowest the toolbar's search gets before the toolbar folds or clips.
pub const SEARCH_MIN_WIDTH: f32 = 100.0;
/// The share of its line a folder's or a plugin's chip takes before its name truncates, which
/// leaves the skill's name the rest.
pub const NAME_CHIP_SHARE: f32 = 0.5;
/// Widest a workspace's name runs in a skill's place trigger before it truncates.
pub const WORKSPACE_CHIP_MAX: f32 = 140.0;
/// Width of the name field that adds or renames a folder in place of its tab.
pub const FOLDER_FIELD_WIDTH: f32 = 160.0;
/// Width of a skill's placement popover: layout measured from the approved labeled-pills
/// prototype (`docs/design/place-popover`).
pub const POPOVER_WIDTH: f32 = 360.0;
/// Tallest the placement popover's workspaces list grows before it scrolls.
pub const POPOVER_LIST_MAX_HEIGHT: f32 = 320.0;
/// Visible diameter of an avatar in a stack of logos.
pub const AVATAR_SIZE: f32 = 18.0;
/// The ring around an avatar, a border in the fill behind the stack.
pub const AVATAR_RING: f32 = 2.0;
/// How far each avatar overlaps the one before it.
pub const AVATAR_OVERLAP: f32 = 5.0;
/// Avatars a stack shows before the rest collapse into `+N`.
pub const AVATAR_LIMIT: usize = 4;
/// Length of a dash in the outline of a choice that is not applied yet.
pub const DASH: f32 = 3.0;
/// Gap between two dashes of that outline.
pub const DASH_GAP: f32 = 3.0;
/// Opacity of the text color in a dashed outline: as faint as `border`, yet visible on the page
/// fill.
pub const DASHED_INK: f32 = 0.24;

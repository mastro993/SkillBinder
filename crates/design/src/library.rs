//! Library metrics in points, on the shared scales.

use crate::tokens::space;

/// Height of the toolbar row: GPUI Kit's standard control height, which its search field,
/// segmented filters, and Updates chip take.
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
/// Updates chip, and List and Grid (583), with room for longer counts.
pub const FOLD_SEGMENTS: f32 = 640.0;
/// Below this width a grid tile counts a skill's workspaces in one chip.
pub const NARROW_TILE: f32 = 200.0;
/// Width of a skill's placement popover: layout measured from the approved labeled-pills
/// prototype (`docs/design/place-popover`).
pub const POPOVER_WIDTH: f32 = 360.0;
/// Tallest the placement popover's workspaces list grows before it scrolls.
pub const POPOVER_LIST_MAX_HEIGHT: f32 = 320.0;

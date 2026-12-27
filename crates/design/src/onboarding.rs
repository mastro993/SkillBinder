//! Onboarding metrics in points: its centered column and the button row pinned under it.

use crate::tokens::space;

/// Width of a step's column: layout measured from the approved onboarding prototype.
pub const COLUMN: f32 = 384.0;
/// Width of Choose your agents' column, which holds three columns of tiles.
pub const WIDE_COLUMN: f32 = 576.0;
/// Space between a step's content and its button row.
pub const BUTTONS_GAP: f32 = space::XXXL;
/// How far content taller than the window fades out over the button row.
pub const FADE: f32 = space::XXL;

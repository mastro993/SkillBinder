//! Typed contracts shared by the embedded engine, client, and native views.

mod activation;
mod app_update;
mod catalog;
pub mod command_line;
mod command_line_tool;
mod error;
mod install;
mod library;
mod lifecycle;
mod mcp_clients;
mod plugins;
mod preview;
mod repository;
mod scan;
mod skills_sh;
mod sync;
mod update_review;
mod workspaces;

pub use activation::*;
pub use app_update::*;
pub use catalog::*;
pub use command_line_tool::*;
pub use error::*;
pub use install::*;
pub use library::*;
pub use lifecycle::*;
pub use mcp_clients::*;
pub use plugins::*;
pub use preview::*;
pub use repository::*;
pub use scan::*;
pub use skills_sh::*;
pub use sync::*;
pub use update_review::*;
pub use workspaces::*;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

macro_rules! identifier {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);
        impl $name {
            /// Creates an opaque identifier.
            pub fn new() -> Self {
                Self(uuid::Uuid::new_v4().to_string())
            }
            /// Returns the serialized identifier.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}
identifier!(PresetId, "A preset identity.");
identifier!(FolderId, "A library folder identity.");
identifier!(CandidateId, "An opaque found skill identity.");
identifier!(PlanId, "An immutable import plan and replay key.");
identifier!(
    WorkspaceId,
    "A workspace identity, independent of its folder path."
);
identifier!(GrantId, "A short-lived, single-use native directory grant.");
identifier!(RepositoryId, "A repository identity on this device.");

/// A library skill's slug: its directory name under `skills/`, the same on every device.
#[derive(
    Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct SkillId(pub String);
impl SkillId {
    /// Returns the slug.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Display for SkillId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

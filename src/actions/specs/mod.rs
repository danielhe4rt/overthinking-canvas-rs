//! What the agent and the review page do with the specs of a product. The MCP tools and the web
//! handlers call these same functions.

mod check;
mod decisions;
mod doubts;
mod freezes;
mod scope;
mod timeline;

pub use check::{CheckError, CheckInput, Checked, check};
pub use decisions::decide;
pub use doubts::{Doubt, answer, doubts};
pub use freezes::freeze;
pub use scope::{FeatureFile, RepoFeatures, Scope, scope};
pub use timeline::{CheckSummary, Timeline, TimelineEvent, TimelineKind, timeline};

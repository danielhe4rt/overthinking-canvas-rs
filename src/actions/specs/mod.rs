//! What the agent and the review page do with the specs of a product. The MCP tools and the web
//! handlers call these same functions.

mod check;
mod doubts;
mod scope;

pub use check::{CheckError, CheckInput, Checked, check};
pub use doubts::{Doubt, answer, doubts};
pub use scope::{FeatureFile, RepoFeatures, Scope, scope};

use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{OutReason, SpecProduct, User, Verdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DecisionEventKind {
    Decided,
    Cleared,
    Answered,
}

/// One change of a decision, never updated: a verdict set or changed, a decision cleared, or the
/// agent's answer to a doubt (in `note`). `user_id` is null for the agent.
#[model]
pub struct SpecDecisionEvent {
    pub id: i64,
    pub spec_product_id: i64,
    pub anchor: String,
    pub kind: DecisionEventKind,
    pub verdict: Option<Verdict>,
    pub reason: Option<OutReason>,
    pub note: Option<String>,
    pub user_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub spec_product: BelongsTo<SpecProduct>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

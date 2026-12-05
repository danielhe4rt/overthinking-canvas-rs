use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::SpecProduct;

/// What a member decided about a scenario: it enters the release, stays out, or needs an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    In,
    Out,
    Doubt,
}

/// Why a scenario stays out: kept for later, or not planned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OutReason {
    Backlog,
    Discard,
}

/// The verdict on one scenario of a product, by its anchor (`CNV-01/S2`). A doubt carries the
/// question in `note` and, once the agent answers, the `answer`.
#[model]
pub struct SpecDecision {
    pub id: i64,
    pub spec_product_id: i64,
    pub anchor: String,
    pub verdict: Verdict,
    pub reason: Option<OutReason>,
    pub note: Option<String>,
    pub answer: Option<String>,
    pub answered_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub spec_product: BelongsTo<SpecProduct>,
}

impl SpecDecision {
    /// The tag a freeze writes for this decision, or `None` for a doubt.
    pub fn tag(&self, release: &str) -> Option<String> {
        match (self.verdict, self.reason) {
            (Verdict::In, _) => Some(format!("@{release}")),
            (Verdict::Out, Some(OutReason::Discard)) => Some("@discard".to_owned()),
            (Verdict::Out, _) => Some("@backlog".to_owned()),
            (Verdict::Doubt, _) => None,
        }
    }
}

#[factory(SpecDecision)]
pub struct SpecDecisionFactory;

impl SpecDecisionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SpecDecision> {
        create!(SpecDecision {
            spec_product: SpecProduct::factory(),
            anchor: format!("CNV-01/S{}", fake.unique().number(1..100_000_i64)),
            verdict: Verdict::In,
        })
    }

    pub fn doubt(self, note: &'static str) -> Self {
        self.state(move |decision, _| decision.verdict(Verdict::Doubt).note(note))
    }
}

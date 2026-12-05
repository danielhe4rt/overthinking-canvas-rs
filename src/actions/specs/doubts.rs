use laravel::model::update;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{DecisionEventKind, SpecDecision, SpecProduct, Verdict};

/// A scenario a member marked Doubt, with the titles from the latest check of the product.
#[derive(Clone, Debug, Serialize)]
pub struct Doubt {
    pub anchor: String,
    pub spec_title: Option<String>,
    pub scenario_title: Option<String>,
    pub note: Option<String>,
    pub answer: Option<String>,
    pub answered_at: Option<Timestamp>,
}

/// Every Doubt of the product, in anchor order.
pub async fn doubts(product: &SpecProduct) -> laravel::Result<Vec<Doubt>> {
    let decisions = product
        .decisions()
        .filter(SpecDecision::verdict.eq(Verdict::Doubt))
        .order_by(SpecDecision::anchor)
        .get()
        .await?;
    let latest = product.latest_check(None).await?;

    Ok(decisions
        .into_iter()
        .map(|decision| {
            let found = latest
                .as_ref()
                .and_then(|check| check.document.0.scenario(&decision.anchor))
                .map(|(spec, scenario)| (spec.title.clone(), scenario.title.clone()));
            let (spec_title, scenario_title) = found.unzip();

            Doubt {
                anchor: decision.anchor,
                spec_title,
                scenario_title,
                note: decision.note,
                answer: decision.answer,
                answered_at: decision.answered_at,
            }
        })
        .collect())
}

/// Stores the agent's answer on a Doubt. A new answer replaces the last one, and the verdict
/// stays Doubt until a member decides. `None` when the anchor has no Doubt.
pub async fn answer(product: &SpecProduct, anchor: &str, answer: &str) -> laravel::Result<Option<SpecDecision>> {
    let doubt = product
        .decisions()
        .filter(SpecDecision::anchor.eq(anchor) & SpecDecision::verdict.eq(Verdict::Doubt))
        .first()
        .await?;
    let Some(mut doubt) = doubt else {
        return Ok(None);
    };

    let answer = answer.trim();
    update!(doubt {
        answer,
        answered_at: laravel::now(),
    })
    .await?;
    let note = Some(answer.to_owned());
    super::decisions::log(
        product,
        anchor,
        DecisionEventKind::Answered,
        Some(Verdict::Doubt),
        None,
        note,
        None,
    )
    .await?;

    Ok(Some(doubt))
}

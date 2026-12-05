use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::models::{OutReason, SpecDecision, SpecProduct, Verdict};

/// Sets the verdict of a scenario, one decision per anchor. An Out without a reason is backlog,
/// and In or Doubt keep no reason. A new verdict clears the answer to the old doubt. `None`
/// removes the decision.
pub async fn decide(
    product: &SpecProduct,
    anchor: &str,
    verdict: Option<Verdict>,
    reason: Option<OutReason>,
    note: Option<String>,
) -> laravel::Result<Option<SpecDecision>> {
    let existing = product
        .decisions()
        .filter(SpecDecision::anchor.eq(anchor))
        .first()
        .await?;
    let Some(verdict) = verdict else {
        if let Some(decision) = existing {
            decision.delete().await?;
        }
        return Ok(None);
    };
    let reason = match verdict {
        Verdict::Out => Some(reason.unwrap_or(OutReason::Backlog)),
        Verdict::In | Verdict::Doubt => None,
    };
    let note = note.map(|note| note.trim().to_owned()).filter(|note| !note.is_empty());

    let Some(mut decision) = existing else {
        let decision = create!(SpecDecision {
            spec_product_id: product.id,
            anchor,
            verdict,
            reason,
            note,
        })
        .await?;
        return Ok(Some(decision));
    };

    let is_new_verdict = decision.verdict != verdict;
    let (answer, answered_at): (Option<String>, Option<Timestamp>) = match is_new_verdict {
        true => (None, None),
        false => (decision.answer.clone(), decision.answered_at),
    };
    update!(decision {
        verdict,
        reason,
        note,
        answer,
        answered_at,
    })
    .await?;

    Ok(Some(decision))
}

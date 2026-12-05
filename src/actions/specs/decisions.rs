use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::models::{DecisionEventKind, OutReason, SpecDecision, SpecDecisionEvent, SpecProduct, User, Verdict};

/// Sets the verdict of a scenario, one decision per anchor. An Out without a reason is backlog,
/// and In or Doubt keep no reason. A new verdict clears the answer to the old doubt. `None`
/// removes the decision. Each change is also written to the decision log, under `by`.
pub async fn decide(
    product: &SpecProduct,
    by: &User,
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
            log(
                product,
                anchor,
                DecisionEventKind::Cleared,
                None,
                None,
                None,
                Some(by.id),
            )
            .await?;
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
            note: note.clone(),
        })
        .await?;
        log(
            product,
            anchor,
            DecisionEventKind::Decided,
            Some(verdict),
            reason,
            note,
            Some(by.id),
        )
        .await?;
        return Ok(Some(decision));
    };

    let is_unchanged = decision.verdict == verdict && decision.reason == reason && decision.note == note;
    if is_unchanged {
        return Ok(Some(decision));
    }
    let is_new_verdict = decision.verdict != verdict;
    let (answer, answered_at): (Option<String>, Option<Timestamp>) = match is_new_verdict {
        true => (None, None),
        false => (decision.answer.clone(), decision.answered_at),
    };
    update!(decision {
        verdict,
        reason,
        note: note.clone(),
        answer,
        answered_at,
    })
    .await?;
    log(
        product,
        anchor,
        DecisionEventKind::Decided,
        Some(verdict),
        reason,
        note,
        Some(by.id),
    )
    .await?;

    Ok(Some(decision))
}

/// Appends one change to the decision log of the product. `user_id` is `None` for the agent.
pub async fn log(
    product: &SpecProduct,
    anchor: &str,
    kind: DecisionEventKind,
    verdict: Option<Verdict>,
    reason: Option<OutReason>,
    note: Option<String>,
    user_id: Option<i64>,
) -> laravel::Result<SpecDecisionEvent> {
    create!(SpecDecisionEvent {
        spec_product_id: product.id,
        anchor,
        kind,
        verdict,
        reason,
        note,
        user_id,
    })
    .await
}

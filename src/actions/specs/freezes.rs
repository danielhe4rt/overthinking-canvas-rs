use std::collections::BTreeMap;

use laravel::db::Json;
use laravel::model::create;
use laravel::validation::InvalidInput;

use crate::models::{SpecDecision, SpecFreeze, SpecProduct, Verdict};

/// Stores the scope of `release` as a tag per decided scenario: `@<release>` for In, `@backlog`
/// or `@discard` for Out. Fails as invalid input on `release` while any doubt is open.
pub async fn freeze(product: &SpecProduct, release: &str) -> laravel::Result<SpecFreeze> {
    let decisions = product.decisions().order_by(SpecDecision::anchor).get().await?;

    let doubts = decisions
        .iter()
        .filter(|decision| decision.verdict == Verdict::Doubt)
        .count();
    if doubts > 0 {
        return Err(InvalidInput::new()
            .with(
                "release",
                format!("Decide every doubt before you freeze the scope: {doubts} still open."),
            )
            .into());
    }

    let tags: BTreeMap<String, String> = decisions
        .iter()
        .filter_map(|decision| Some((decision.anchor.clone(), decision.tag(release)?)))
        .collect();

    create!(SpecFreeze {
        spec_product_id: product.id,
        release,
        tags: Json(tags),
    })
    .await
}

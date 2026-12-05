use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::specs;
use crate::models::{OutReason, SpecCheck, SpecDecision, SpecFreeze, SpecProduct, Team, Verdict};
use crate::support::specs::{RoleEntry, Spec};

#[laravel::query]
pub struct ShowParams {
    repo: Option<String>,
}

#[derive(Serialize)]
struct ProductRow {
    slug: String,
    name: String,
    repos: Vec<RepoRow>,
    specs: usize,
    scenarios: usize,
    decided: usize,
    doubts: usize,
}

#[derive(Serialize)]
struct RepoRow {
    repo: String,
    commit: String,
    checked_at: Timestamp,
}

#[derive(Serialize)]
struct RepoCheck {
    repo: String,
    commit: String,
    stack: Option<String>,
    checked_at: Timestamp,
}

#[derive(Serialize)]
struct CheckDetail {
    #[serde(flatten)]
    repo: RepoCheck,
    warnings: Vec<String>,
    roles: Vec<RoleEntry>,
    roles_md: Option<String>,
    specs: Vec<Spec>,
}

#[derive(Serialize)]
struct DecisionDetail {
    verdict: Verdict,
    reason: Option<OutReason>,
    note: Option<String>,
    answer: Option<String>,
    answered_at: Option<Timestamp>,
}

#[derive(Serialize)]
struct FreezeDetail {
    release: String,
    created_at: Timestamp,
    tags: BTreeMap<String, String>,
}

/// Every spec product of the team, with the latest check of each repo and how far the review is.
pub async fn index(team: Team) -> laravel::Result<Page> {
    let products = team.spec_products().order_by(SpecProduct::name).get().await?;
    let mut rows = Vec::with_capacity(products.len());
    for product in &products {
        rows.push(product_row(product).await?);
    }

    Ok(inertia::render("Specs/Index", props! { products => rows }))
}

/// The review of a product on one repo: the latest check of `?repo=`, or of the repo checked
/// last. Decisions and the freeze belong to the product, the coverage to the repo. The timeline
/// is sent only when the page asks for it.
pub async fn show(spec_product: SpecProduct, Query(params): Query<ShowParams>) -> laravel::Result<Page> {
    let checks = spec_product.latest_checks().await?;
    let check = match params.repo.as_deref() {
        Some(repo) => checks.iter().find(|check| check.repo == repo),
        None => checks.first(),
    }
    .or_abort(404)?;
    let decisions = spec_product.decisions().get().await?;
    let freeze = spec_product.latest_freeze().await?;
    let timeline_check = check.clone();

    Ok(inertia::render(
        "Specs/Show",
        props! {
            product => props! { slug => spec_product.slug.clone(), name => spec_product.name.clone() },
            repos => checks.iter().map(repo_check).collect::<Vec<_>>(),
            repo => check.repo.clone(),
            check => check_detail(check),
            coverage => check.coverage.0.clone(),
            decisions => decisions.into_iter().map(decision_entry).collect::<BTreeMap<_, _>>(),
            freeze => freeze.map(freeze_detail),
            timeline => inertia::optional(move || async move { specs::timeline(&spec_product, &timeline_check).await }),
        },
    ))
}

async fn product_row(product: &SpecProduct) -> laravel::Result<ProductRow> {
    let checks = product.latest_checks().await?;
    let verdicts = product.decisions().pluck(SpecDecision::verdict).await?;
    let latest = checks.first().map(|check| &check.document.0);

    Ok(ProductRow {
        slug: product.slug.clone(),
        name: product.name.clone(),
        repos: checks
            .iter()
            .map(|check| RepoRow {
                repo: check.repo.clone(),
                commit: check.commit.clone(),
                checked_at: check.created_at,
            })
            .collect(),
        specs: latest.map_or(0, |document| document.specs.len()),
        scenarios: latest.map_or(0, |document| document.scenario_count()),
        decided: verdicts.iter().filter(|verdict| **verdict != Verdict::Doubt).count(),
        doubts: verdicts.iter().filter(|verdict| **verdict == Verdict::Doubt).count(),
    })
}

fn repo_check(check: &SpecCheck) -> RepoCheck {
    RepoCheck {
        repo: check.repo.clone(),
        commit: check.commit.clone(),
        stack: check.stack.clone(),
        checked_at: check.created_at,
    }
}

fn check_detail(check: &SpecCheck) -> CheckDetail {
    let document = &check.document.0;

    CheckDetail {
        repo: repo_check(check),
        warnings: check.warnings.0.clone(),
        roles: document.roles.clone(),
        roles_md: document.roles_md.clone(),
        specs: document.specs.clone(),
    }
}

fn decision_entry(decision: SpecDecision) -> (String, DecisionDetail) {
    let detail = DecisionDetail {
        verdict: decision.verdict,
        reason: decision.reason,
        note: decision.note,
        answer: decision.answer,
        answered_at: decision.answered_at,
    };

    (decision.anchor, detail)
}

fn freeze_detail(freeze: SpecFreeze) -> FreezeDetail {
    FreezeDetail {
        release: freeze.release,
        created_at: freeze.created_at,
        tags: freeze.tags.0,
    }
}

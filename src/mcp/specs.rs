use serde_json::{Value, json};

use super::Caller;
use super::tools::{Arguments, ToolFailure, ToolResult, to_value};
use crate::actions::specs::{self, CheckError, CheckInput};
use crate::models::{SpecProduct, Team};
use crate::support::specs::SpecFile;

pub async fn check(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let input = CheckInput {
        product: arguments.required_string("product")?,
        product_name: arguments.string("product_name")?,
        repo: arguments.required_string("repo")?,
        commit: arguments.required_string("commit")?,
        stack: arguments.string("stack")?,
        files: files(arguments)?,
        coverage: arguments.get("coverage").cloned(),
        dry_run: arguments.boolean("dry_run")?.unwrap_or(false),
    };
    let repo = input.repo.clone();

    let checked = match specs::check(&caller.team, input).await {
        Ok(checked) => checked,
        Err(CheckError::Invalid(errors)) => return Err(ToolFailure::Refused(json!({ "errors": errors }))),
        Err(CheckError::Failed(error)) => return Err(error.into()),
    };
    let doubts = match &checked.product {
        Some(product) => specs::doubts(product).await?,
        None => Vec::new(),
    };
    let url = match (&checked.check, &checked.product) {
        (Some(_), Some(product)) => Some(review_url(&caller.team, product, &repo)),
        _ => None,
    };

    Ok(json!({
        "product": checked.product.as_ref().map(|product| &product.slug),
        "repo": repo,
        "check": checked.check.as_ref().map(|check| check.id),
        "dry_run": checked.check.is_none(),
        "specs": checked.specs,
        "scenarios": checked.scenarios,
        "warnings": checked.warnings,
        "url": url,
        "doubts": doubts,
    }))
}

pub async fn doubts(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let product = find_product(arguments, caller).await?;

    to_value(specs::doubts(&product).await?)
}

pub async fn answer(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let product = find_product(arguments, caller).await?;
    let anchor = arguments.required_string("anchor")?;
    let answer = arguments.required_string("answer")?;

    let decision = specs::answer(&product, &anchor, &answer).await?.ok_or_else(|| {
        ToolFailure::refuse(format!(
            "{anchor} has no doubt in \"{}\". See spec_doubts.",
            product.slug
        ))
    })?;

    Ok(json!({
        "anchor": decision.anchor,
        "verdict": decision.verdict,
        "answer": decision.answer,
        "answered_at": decision.answered_at,
    }))
}

pub async fn scope(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let product = find_product(arguments, caller).await?;

    to_value(specs::scope(&product).await?)
}

/// The Specs/Show page of the product, opened on `repo`.
pub fn review_url(team: &Team, product: &SpecProduct, repo: &str) -> String {
    format!(
        "{}/t/{}/specs/{}?repo={}",
        laravel::config().app.url.trim_end_matches('/'),
        team.slug,
        product.slug,
        query_value(repo)
    )
}

async fn find_product(arguments: &Arguments, caller: &Caller) -> Result<SpecProduct, ToolFailure> {
    let slug = arguments.required_string("product")?;

    caller
        .team
        .spec_products()
        .filter(SpecProduct::slug.eq(&slug))
        .first()
        .await?
        .ok_or_else(|| {
            ToolFailure::refuse(format!(
                "the product \"{slug}\" does not exist. Send a spec_check first."
            ))
        })
}

fn files(arguments: &Arguments) -> Result<Vec<SpecFile>, ToolFailure> {
    let refused = || ToolFailure::refuse("files must be a list of { path, content }");
    let Some(Value::Array(items)) = arguments.get("files") else {
        return Err(refused());
    };

    items
        .iter()
        .map(|item| {
            let path = item.get("path").and_then(Value::as_str);
            let content = item.get("content").and_then(Value::as_str);
            match (path, content) {
                (Some(path), Some(content)) => Ok(SpecFile {
                    path: path.to_owned(),
                    content: content.to_owned(),
                }),
                _ => Err(refused()),
            }
        })
        .collect()
}

fn query_value(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

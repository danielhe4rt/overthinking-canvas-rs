use std::collections::BTreeMap;

use laravel::prelude::*;
use serde_json::Value;

use laravel::auth::Auth;

use crate::actions::canvases;
use crate::http::access;
use crate::models::{Canvas, Question, Team, User};
use crate::support::canvas::{EnginePayload, engine_view};

#[laravel::query]
pub struct ViewParams {
    v: Option<i64>,
    embed: Option<String>,
}

pub async fn show(
    team: Team,
    canvas: Canvas,
    Query(params): Query<ViewParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    if let Some(refusal) = access::refuse(&team, &auth, &request).await? {
        return Ok(refusal);
    }

    let version = canvas.find_version(params.v).await?.or_abort(404)?;
    let questions = canvas.questions().get().await?;
    let is_embedded = matches!(params.embed.as_deref(), Some("1" | "true"));

    let payload = EnginePayload {
        slug: &canvas.slug,
        version: version.number,
        latest: canvas.current_version,
        embed: is_embedded,
        document: &version.document,
        transcript: version.transcript.as_ref(),
        badges: badges(&questions, &version.document),
        lang: None,
        labs: canvases::lab_history(&canvas, &version).await?,
    };

    Ok(engine_view(&version.document, &payload, None).into_response())
}

/// How many questions sit on each anchor that shows up on this document.
fn badges<'q>(questions: &'q [Question], document: &Value) -> BTreeMap<&'q str, usize> {
    let mut badges = BTreeMap::new();
    for question in questions.iter().filter(|question| question.is_located_in(document)) {
        *badges.entry(question.anchor.as_str()).or_insert(0) += 1;
    }

    badges
}

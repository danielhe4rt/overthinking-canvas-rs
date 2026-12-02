use std::collections::HashMap;

use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use super::Caller;
use super::canvases::{canvas_url, find_canvas};
use super::tools::{Arguments, ToolFailure, ToolResult, to_value};
use crate::actions::canvases;
use crate::http::props::{ReplySummary, sort_open_first};
use crate::models::{Author, CanvasVersion, Question, QuestionStatus, Reply, Team};
use crate::support::canvas::{frame_title, frames};

/// A question as the agent needs it to answer: where it sits, what the item said when it was asked,
/// whether the latest version still has it, and the thread so far.
#[derive(Serialize)]
struct QuestionEntry {
    id: i64,
    slug: String,
    canvas_title: String,
    version_number: i64,
    latest_version: i64,
    anchor: String,
    frame_id: String,
    frame_title: String,
    label: String,
    body: String,
    status: QuestionStatus,
    item: Value,
    located_in_latest: bool,
    created_at: Timestamp,
    replies: Vec<ReplySummary>,
    url: String,
}

pub async fn index(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let status = status_filter(arguments)?;
    let mut query = caller.team.questions().await?;
    if arguments.string("slug")?.is_some() {
        let canvas = find_canvas(arguments, caller).await?;
        query = query.filter(Question::canvas_id.eq(canvas.id));
    }
    if let Some(status) = status {
        query = query.filter(Question::status.eq(status));
    }

    let mut questions = query
        .with((
            Question::canvas,
            Question::replies.query(|replies| replies.order_by(Reply::id)),
        ))
        .get()
        .await?;
    sort_open_first(&mut questions);
    let documents = documents_of(&questions).await?;

    let entries: Vec<QuestionEntry> = questions
        .iter()
        .map(|question| entry(question, &documents, &caller.team))
        .collect();

    to_value(entries)
}

pub async fn answer(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let id = arguments.required_integer("question_id")?;
    let body = arguments.required_string("body")?;
    let version = arguments.integer("version")?;

    let mut question = caller
        .team
        .questions()
        .await?
        .filter(Question::id.eq(id))
        .first()
        .await?
        .ok_or_else(|| ToolFailure::refuse(format!("question {id} does not exist. See canvas_questions.")))?;

    let reply = canvases::reply(&mut question, Author::Agent, &body, version)
        .await
        .map_err(refusal)?;

    Ok(json!({
        "question_id": question.id,
        "status": question.status,
        "reply": ReplySummary::from(&reply),
    }))
}

fn status_filter(arguments: &Arguments) -> Result<Option<QuestionStatus>, ToolFailure> {
    match arguments.string("status")?.as_deref().unwrap_or("open") {
        "open" => Ok(Some(QuestionStatus::Open)),
        "answered" => Ok(Some(QuestionStatus::Answered)),
        "resolved" => Ok(Some(QuestionStatus::Resolved)),
        "all" => Ok(None),
        other => Err(ToolFailure::refuse(format!(
            "status \"{other}\" does not exist. Use open, answered, resolved or all."
        ))),
    }
}

fn entry(question: &Question, documents: &HashMap<(i64, i64), CanvasVersion>, team: &Team) -> QuestionEntry {
    let canvas = &*question.canvas;
    let asked_on = documents.get(&(canvas.id, question.version_number));
    let latest = documents.get(&(canvas.id, canvas.current_version));

    let frame_title = asked_on
        .and_then(|version| {
            frames(&version.document)
                .iter()
                .find(|frame| frame.get("id").and_then(Value::as_str) == Some(question.frame_id.as_str()))
        })
        .map_or_else(|| question.frame_id.clone(), frame_title);

    QuestionEntry {
        id: question.id,
        slug: canvas.slug.clone(),
        canvas_title: canvas.title.clone(),
        version_number: question.version_number,
        latest_version: canvas.current_version,
        anchor: question.anchor.clone(),
        frame_id: question.frame_id.clone(),
        frame_title,
        label: question.label.clone(),
        body: question.body.clone(),
        status: question.status,
        item: question.item.clone(),
        located_in_latest: latest.is_some_and(|version| question.is_located_in(&version.document)),
        created_at: question.created_at,
        replies: question.replies.iter().map(ReplySummary::from).collect(),
        url: format!(
            "{}?v={}&q={}",
            canvas_url(team, &canvas.slug),
            question.version_number,
            question.id
        ),
    }
}

/// The version each question was asked on and the latest version of its canvas, by
/// `(canvas_id, number)`.
async fn documents_of(questions: &[Question]) -> laravel::Result<HashMap<(i64, i64), CanvasVersion>> {
    let wanted: Vec<(i64, i64)> = questions
        .iter()
        .flat_map(|question| {
            let canvas = &*question.canvas;
            [
                (canvas.id, question.version_number),
                (canvas.id, canvas.current_version),
            ]
        })
        .collect();
    let canvas_ids: Vec<i64> = wanted.iter().map(|(canvas_id, _)| *canvas_id).collect();
    let numbers: Vec<i64> = wanted.iter().map(|(_, number)| *number).collect();

    let candidates = CanvasVersion::query()
        .filter(CanvasVersion::canvas_id.is_in(canvas_ids) & CanvasVersion::number.is_in(numbers))
        .get()
        .await?;

    Ok(candidates
        .into_iter()
        .map(|version| ((version.canvas_id, version.number), version))
        .filter(|(key, _)| wanted.contains(key))
        .collect())
}

fn refusal(error: laravel::Error) -> ToolFailure {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error.into();
    };
    let messages: Vec<String> = invalid.errors().values().flatten().cloned().collect();

    ToolFailure::refuse(messages.join(" "))
}

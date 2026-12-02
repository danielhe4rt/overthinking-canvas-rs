use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::canvases;
use crate::http::props::{CanvasLink, QuestionThread, QuestionWithCanvas, sort_open_first};
use crate::models::{Canvas, CanvasVersion, Question, Reply, Team};

#[laravel::input]
#[validate(anyone)]
pub struct NewQuestion {
    #[validate(required, min_value(1))]
    pub version: i64,
    #[validate(required, max_length(2000))]
    pub anchor: String,
    #[validate(required, max_length(4000))]
    pub body: String,
    #[validate(max_length(200))]
    pub label: Option<String>,
}

/// Every question of every canvas, located against each canvas's latest version.
pub async fn index(team: Team) -> laravel::Result<Page> {
    let mut questions = team
        .questions()
        .await?
        .with((
            Question::canvas,
            Question::replies.query(|replies| replies.order_by(Reply::id)),
        ))
        .get()
        .await?;
    sort_open_first(&mut questions);
    let latest = latest_versions(&questions).await?;

    let questions: Vec<QuestionWithCanvas> = questions
        .iter()
        .map(|question| {
            let located = latest
                .get(&question.canvas_id)
                .is_some_and(|version| question.is_located_in(&version.document));

            QuestionWithCanvas {
                thread: QuestionThread::new(question, located),
                canvas: CanvasLink {
                    slug: question.canvas.slug.clone(),
                    title: question.canvas.title.clone(),
                    people: question.canvas.people.0.clone(),
                },
            }
        })
        .collect();

    Ok(inertia::render("Questions/Index", props! { questions }))
}

pub async fn store(canvas: Canvas, Valid(input): Valid<NewQuestion>) -> laravel::Result<Redirect> {
    canvases::ask(
        &canvas,
        input.version,
        &input.anchor,
        &input.body,
        input.label.as_deref(),
    )
    .await?;

    Ok(Redirect::back())
}

/// The latest version of each canvas the questions belong to, by canvas id.
async fn latest_versions(questions: &[Question]) -> laravel::Result<HashMap<i64, CanvasVersion>> {
    let canvases: Vec<&Canvas> = questions.iter().map(|question| &*question.canvas).collect();
    let ids: Vec<i64> = canvases.iter().map(|canvas| canvas.id).collect();
    let numbers: Vec<i64> = canvases.iter().map(|canvas| canvas.current_version).collect();

    let candidates = CanvasVersion::query()
        .filter(CanvasVersion::canvas_id.is_in(ids) & CanvasVersion::number.is_in(numbers))
        .get()
        .await?;

    Ok(candidates
        .into_iter()
        .filter(|version| {
            canvases
                .iter()
                .any(|canvas| canvas.id == version.canvas_id && canvas.current_version == version.number)
        })
        .map(|version| (version.canvas_id, version))
        .collect())
}

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::props::{CanvasSummary, ExportLink, QuestionThread, VersionSummary, sort_open_first};
use crate::models::{Canvas, CanvasExport, CanvasVersion, Project, Question, QuestionStatus, Reply, Team};

#[laravel::query]
pub struct ShowParams {
    v: Option<i64>,
    q: Option<i64>,
}

pub async fn index(team: Team) -> laravel::Result<Page> {
    let canvases = CanvasSummary::of_team(&team).await?;

    Ok(inertia::render("Canvases/Index", props! { canvases }))
}

pub async fn show(team: Team, canvas: Canvas, Query(params): Query<ShowParams>) -> laravel::Result<Page> {
    let version = canvas.find_version(params.v).await?.or_abort(404)?;
    let versions = canvas.versions().order_by(CanvasVersion::number.desc()).get().await?;
    let mut questions = canvas
        .questions()
        .with(Question::replies.query(|replies| replies.order_by(Reply::id)))
        .get()
        .await?;
    sort_open_first(&mut questions);
    let exports = canvas.exports().order_by(CanvasExport::id.desc()).get().await?;
    let project = match canvas.project_id {
        Some(id) => Project::find(id).await?,
        None => None,
    };

    let open_questions = questions
        .iter()
        .filter(|question| question.status == QuestionStatus::Open)
        .count() as i64;
    let focus_question = params
        .q
        .filter(|id| questions.iter().any(|question| question.id == *id));
    let threads: Vec<QuestionThread> = questions
        .iter()
        .map(|question| QuestionThread::new(question, question.is_located_in(&version.document)))
        .collect();

    Ok(inertia::render(
        "Canvases/Show",
        props! {
            canvas => CanvasSummary::new(&canvas, &team, project.as_ref(), open_questions),
            version => VersionSummary::from(&version),
            versions => versions.iter().map(VersionSummary::from).collect::<Vec<_>>(),
            questions => threads,
            view_url => format!("/t/{}/c/{}/view?v={}&embed=1", team.slug, canvas.slug, version.number),
            export_url => format!("/t/{}/c/{}/export?v={}", team.slug, canvas.slug, version.number),
            exports => exports.iter().map(ExportLink::from).collect::<Vec<_>>(),
            focus_question,
        },
    ))
}

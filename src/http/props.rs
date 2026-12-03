//! The shapes the Inertia pages read (`resources/js/types`), shared with the MCP handler.

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Author, Canvas, CanvasExport, CanvasVersion, Project, Question, QuestionStatus, Reply, Team};
use crate::support::canvas::{FrameChanges, PersonSummary};

/// A canvas card on the list, and the header of the viewer.
#[derive(Clone, Debug, Serialize)]
pub struct CanvasSummary {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub date: String,
    pub kind: Option<String>,
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub people: Vec<PersonSummary>,
    pub frame_count: i64,
    pub action_count: i64,
    pub has_transcript: bool,
    pub current_version: i64,
    pub open_questions: i64,
    pub thumb_url: Option<String>,
    pub thumb_dark_url: Option<String>,
    pub updated_at: Timestamp,
}

impl CanvasSummary {
    pub fn new(canvas: &Canvas, team: &Team, project: Option<&Project>, open_questions: i64) -> Self {
        let thumb_url = canvas.thumb_path.as_ref().map(|_| {
            format!(
                "/t/{}/c/{}/thumb.png?v={}",
                team.slug, canvas.slug, canvas.current_version
            )
        });
        let thumb_dark_url = canvas
            .thumb_dark_path
            .as_ref()
            .and(thumb_url.as_ref())
            .map(|url| format!("{url}&theme=dark"));

        Self {
            slug: canvas.slug.clone(),
            title: canvas.title.clone(),
            summary: canvas.summary.clone(),
            date: canvas.date.clone(),
            kind: canvas.kind.clone(),
            project: project
                .map(|project| project.name.clone())
                .or_else(|| canvas.project.clone()),
            tags: canvas.tags.0.clone(),
            people: canvas.people.0.clone(),
            frame_count: canvas.frame_count,
            action_count: canvas.action_count,
            has_transcript: canvas.has_transcript,
            current_version: canvas.current_version,
            open_questions,
            thumb_url,
            thumb_dark_url,
            updated_at: canvas.updated_at,
        }
    }

    /// Every canvas of `team`, by date and then by last update, newest first, with its open
    /// questions counted.
    pub async fn of_team(team: &Team) -> laravel::Result<Vec<Self>> {
        let canvases = team
            .canvases()
            .order_by(Canvas::date.desc())
            .order_by(Canvas::updated_at.desc())
            .order_by(Canvas::id.desc())
            .get()
            .await?;
        let open_by_canvas = open_questions_by_canvas(&canvases).await?;
        let projects = team.projects().get().await?;
        let project_of = |canvas: &Canvas| projects.iter().find(|project| Some(project.id) == canvas.project_id);

        Ok(canvases
            .iter()
            .map(|canvas| {
                let open = open_by_canvas.get(&canvas.id).copied().unwrap_or(0);
                Self::new(canvas, team, project_of(canvas), open)
            })
            .collect())
    }
}

/// A version in the viewer's history.
#[derive(Clone, Debug, Serialize)]
pub struct VersionSummary {
    pub number: i64,
    pub note: Option<String>,
    pub author: Author,
    pub created_at: Timestamp,
    pub warnings: Vec<String>,
    pub changes: FrameChanges,
}

impl From<&CanvasVersion> for VersionSummary {
    fn from(version: &CanvasVersion) -> Self {
        Self {
            number: version.number,
            note: version.note.clone(),
            author: version.author,
            created_at: version.created_at,
            warnings: version.warnings.0.clone(),
            changes: version.changes.clone(),
        }
    }
}

/// A version's HTML hosted on WaifuVault, as the export menu links it.
#[derive(Clone, Debug, Serialize)]
pub struct ExportLink {
    pub version_number: i64,
    pub url: String,
    pub created_at: Timestamp,
}

impl From<&CanvasExport> for ExportLink {
    fn from(export: &CanvasExport) -> Self {
        Self {
            version_number: export.version_number,
            url: export.url.clone(),
            created_at: export.created_at,
        }
    }
}

/// A question with its thread. `located` says whether it shows up on the version being viewed.
#[derive(Clone, Debug, Serialize)]
pub struct QuestionThread {
    pub id: i64,
    pub version_number: i64,
    pub anchor: String,
    pub frame_id: String,
    pub label: String,
    pub body: String,
    pub status: QuestionStatus,
    pub created_at: Timestamp,
    pub located: bool,
    pub replies: Vec<ReplySummary>,
}

impl QuestionThread {
    /// Needs the question's replies loaded, oldest first.
    pub fn new(question: &Question, located: bool) -> Self {
        Self {
            id: question.id,
            version_number: question.version_number,
            anchor: question.anchor.clone(),
            frame_id: question.frame_id.clone(),
            label: question.label.clone(),
            body: question.body.clone(),
            status: question.status,
            created_at: question.created_at,
            located,
            replies: question.replies.iter().map(ReplySummary::from).collect(),
        }
    }
}

/// A question on the list of every question, with the canvas it belongs to.
#[derive(Clone, Debug, Serialize)]
pub struct QuestionWithCanvas {
    #[serde(flatten)]
    pub thread: QuestionThread,
    pub canvas: CanvasLink,
}

#[derive(Clone, Debug, Serialize)]
pub struct CanvasLink {
    pub slug: String,
    pub title: String,
    pub people: Vec<PersonSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReplySummary {
    pub id: i64,
    pub author: Author,
    pub body: String,
    pub version_number: Option<i64>,
    pub created_at: Timestamp,
}

impl From<&Reply> for ReplySummary {
    fn from(reply: &Reply) -> Self {
        Self {
            id: reply.id,
            author: reply.author,
            body: reply.body.clone(),
            version_number: reply.version_number,
            created_at: reply.created_at,
        }
    }
}

/// Orders questions open first, then answered, then resolved, newest first within each status.
pub fn sort_open_first(questions: &mut [Question]) {
    questions.sort_by_key(|question| {
        let rank = match question.status {
            QuestionStatus::Open => 0,
            QuestionStatus::Answered => 1,
            QuestionStatus::Resolved => 2,
        };

        (rank, Reverse(question.id))
    });
}

async fn open_questions_by_canvas(canvases: &[Canvas]) -> laravel::Result<HashMap<i64, i64>> {
    let ids: Vec<i64> = canvases.iter().map(|canvas| canvas.id).collect();
    let canvas_ids = Question::query()
        .filter(Question::status.eq(QuestionStatus::Open))
        .filter(Question::canvas_id.is_in(ids))
        .pluck(Question::canvas_id)
        .await?;

    let mut counts = HashMap::new();
    for canvas_id in canvas_ids {
        *counts.entry(canvas_id).or_insert(0) += 1;
    }

    Ok(counts)
}

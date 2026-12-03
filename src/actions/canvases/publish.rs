use laravel::db::{self, Json};
use laravel::model::{create, update};

use super::validate::{DocumentError, Draft, validate};
use crate::actions::teams::slugify;
use crate::models::{Author, Canvas, CanvasVersion, Project, Team};
use crate::support::canvas::{FrameChanges, Summary};

/// A stored version and the canvas it belongs to, with the warnings the agent should still fix.
#[derive(Clone, Debug)]
pub struct Published {
    pub canvas: Canvas,
    pub version: CanvasVersion,
    pub warnings: Vec<String>,
}

/// Validates the draft and stores it as the next version of the team's canvas
/// `{meta.date}-{meta.slug}`, creating the canvas on its first publish and refreshing its summary
/// columns on every one. `meta.project` files the canvas under the team's project of that name,
/// created on first use. The whole write is one transaction, and an invalid draft writes nothing.
pub async fn publish(
    team: &Team,
    draft: &Draft,
    note: Option<String>,
    author: Author,
) -> Result<Published, DocumentError> {
    let validation = validate(draft).await;
    if !validation.is_valid() {
        return Err(DocumentError::Invalid(validation.errors));
    }

    let summary = Summary::of(&draft.document);
    let document = &draft.document;
    let transcript = validation
        .transcript
        .map(serde_json::to_value)
        .transpose()
        .map_err(laravel::Error::from)?;
    let warnings = validation.warnings;
    let note = note.filter(|note| !note.trim().is_empty());

    let stored = db::transaction(async |_| {
        let existing = team.canvases().filter(Canvas::slug.eq(&summary.slug)).first().await?;
        let project = match summary.project.as_deref() {
            Some(name) => project_named(team, name).await?,
            None => None,
        };
        let previous = match &existing {
            Some(canvas) => canvas.find_version(None).await?,
            None => None,
        };
        let current = existing.as_ref().map_or(0, |canvas| canvas.current_version);
        let is_stale = draft.base_version.is_some_and(|base| base != current);
        if is_stale {
            return Ok(None);
        }
        let number = existing.as_ref().map_or(1, |canvas| canvas.current_version + 1);
        let changes = FrameChanges::between(previous.as_ref().map(|version| &version.document), document);

        let canvas = save_canvas(team, existing, project.as_ref(), &summary, number, transcript.is_some()).await?;
        let version = create!(CanvasVersion {
            canvas: &canvas,
            number,
            document: document.clone(),
            transcript,
            warnings: Json(warnings.clone()),
            changes,
            note,
            author,
        })
        .await?;

        Ok(Some((canvas, version)))
    })
    .await?;
    let Some((canvas, version)) = stored else {
        return Err(DocumentError::Invalid(vec![
            "another version was published meanwhile: read the latest one again".to_owned(),
        ]));
    };

    Ok(Published {
        canvas,
        version,
        warnings,
    })
}

/// The team's project for `name`, matched by slug, created when the team has none yet.
pub async fn project_named(team: &Team, name: &str) -> laravel::Result<Option<Project>> {
    let slug = slugify(name);
    if slug.is_empty() {
        return Ok(None);
    }

    if let Some(project) = team.projects().filter(Project::slug.eq(&slug)).first().await? {
        return Ok(Some(project));
    }

    let project = create!(Project {
        team_id: team.id,
        name: name.trim(),
        slug,
    })
    .await?;

    Ok(Some(project))
}

async fn save_canvas(
    team: &Team,
    existing: Option<Canvas>,
    project: Option<&Project>,
    summary: &Summary,
    current_version: i64,
    has_transcript: bool,
) -> laravel::Result<Canvas> {
    let tags = Json(summary.tags.clone());
    let people = Json(summary.people.clone());

    let Some(mut canvas) = existing else {
        return create!(Canvas {
            team_id: team.id,
            project_id: project.map(|project| project.id),
            slug: &summary.slug,
            title: &summary.title,
            summary: &summary.summary,
            date: &summary.date,
            kind: summary.kind.clone(),
            project: summary.project.clone(),
            tags,
            people,
            frame_count: summary.frame_count,
            action_count: summary.action_count,
            has_transcript,
            current_version,
        })
        .await;
    };

    update!(canvas {
        project_id: project.map(|project| project.id),
        title: &summary.title,
        summary: &summary.summary,
        date: &summary.date,
        kind: summary.kind.clone(),
        project: summary.project.clone(),
        tags,
        people,
        frame_count: summary.frame_count,
        action_count: summary.action_count,
        has_transcript,
        current_version,
    })
    .await?;

    Ok(canvas)
}

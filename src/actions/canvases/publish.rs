use laravel::db::{self, Json};
use laravel::model::{create, update};

use super::validate::{DocumentError, Draft, validate};
use crate::models::{Author, Canvas, CanvasVersion};
use crate::support::canvas::{FrameChanges, Summary};

/// A stored version and the canvas it belongs to, with the warnings the agent should still fix.
#[derive(Clone, Debug)]
pub struct Published {
    pub canvas: Canvas,
    pub version: CanvasVersion,
    pub warnings: Vec<String>,
}

/// Validates the draft and stores it as the next version of the canvas `{meta.date}-{meta.slug}`,
/// creating the canvas on its first publish and refreshing its summary columns on every one. The
/// whole write is one transaction, and an invalid draft writes nothing.
pub async fn publish(draft: &Draft, note: Option<String>, author: Author) -> Result<Published, DocumentError> {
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

    let (canvas, version) = db::transaction(async |_| {
        let existing = Canvas::first_where(Canvas::slug.eq(&summary.slug)).await?;
        let previous = match &existing {
            Some(canvas) => canvas.find_version(None).await?,
            None => None,
        };
        let number = existing.as_ref().map_or(1, |canvas| canvas.current_version + 1);
        let changes = FrameChanges::between(previous.as_ref().map(|version| &version.document), document);

        let canvas = save_canvas(existing, &summary, number, transcript.is_some()).await?;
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

        Ok((canvas, version))
    })
    .await?;

    Ok(Published {
        canvas,
        version,
        warnings,
    })
}

async fn save_canvas(
    existing: Option<Canvas>,
    summary: &Summary,
    current_version: i64,
    has_transcript: bool,
) -> laravel::Result<Canvas> {
    let tags = Json(summary.tags.clone());
    let people = Json(summary.people.clone());

    let Some(mut canvas) = existing else {
        return create!(Canvas {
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

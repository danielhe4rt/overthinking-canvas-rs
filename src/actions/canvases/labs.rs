use std::collections::BTreeMap;

use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value};

use super::publish::{Published, publish};
use super::validate::{DocumentError, Draft};
use crate::models::{Author, Canvas, CanvasVersion};
use crate::support::canvas::{
    LabHistory, LabSource, TranscriptBlock, append_to_lab, exportable_lab_ids, lab_histories, lab_ids,
};

/// The history of every lab of the version, up to that version.
pub async fn lab_history(canvas: &Canvas, version: &CanvasVersion) -> laravel::Result<BTreeMap<String, LabHistory>> {
    histories(canvas, version, &lab_ids(&version.document)).await
}

/// The history of the labs of the version that may leave the app in an export.
pub async fn exportable_lab_history(
    canvas: &Canvas,
    version: &CanvasVersion,
) -> laravel::Result<BTreeMap<String, LabHistory>> {
    histories(canvas, version, &exportable_lab_ids(&version.document)).await
}

async fn histories(
    canvas: &Canvas,
    version: &CanvasVersion,
    ids: &[String],
) -> laravel::Result<BTreeMap<String, LabHistory>> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }

    let versions = canvas
        .versions()
        .filter(CanvasVersion::number.le(version.number))
        .order_by(CanvasVersion::number.asc())
        .get()
        .await?;
    let stamps = versions
        .iter()
        .map(|version| Ok((as_text(&version.author)?, as_text(&version.created_at)?)))
        .collect::<laravel::Result<Vec<_>>>()?;
    let sources: Vec<LabSource<'_>> = versions
        .iter()
        .zip(&stamps)
        .map(|(version, (author, at))| LabSource {
            version: version.number,
            author,
            note: version.note.as_deref(),
            at,
            document: &version.document,
        })
        .collect();

    Ok(lab_histories(ids, &sources))
}

fn as_text(value: &impl Serialize) -> laravel::Result<String> {
    let value = serde_json::to_value(value)?;

    Ok(value.as_str().map_or_else(|| value.to_string(), str::to_owned))
}

/// Publishes the next version of the canvas with the additions in one of its labs. With `base`, it
/// refuses when the latest version is another one, so two agents never overwrite each other.
pub async fn append(
    canvas: &Canvas,
    lab: &str,
    additions: &Map<String, Value>,
    note: String,
    base: Option<i64>,
    author: Author,
) -> Result<Published, DocumentError> {
    let latest = canvas.find_version(None).await?.or_abort(404)?;
    let is_stale = base.is_some_and(|base| base != latest.number);
    if is_stale {
        return Err(DocumentError::Invalid(vec![format!(
            "the latest version is v{}: read it again and send base_version {}",
            latest.number, latest.number
        )]));
    }

    let mut document = latest.document.clone();
    let touched =
        append_to_lab(&mut document, lab, additions).map_err(|reason| DocumentError::Invalid(vec![reason]))?;
    if touched == 0 {
        return Err(DocumentError::Invalid(vec![
            "nothing new: every item is already in the lab as it is".to_owned(),
        ]));
    }

    let mut draft = Draft::new(document).with_base_version(latest.number);
    if let Some(transcript) = &latest.transcript {
        let blocks: Vec<TranscriptBlock> = serde_json::from_value(transcript.clone()).map_err(laravel::Error::from)?;
        draft = draft.with_stored_transcript(blocks);
    }
    let team = canvas.owner_team().await?;

    publish(&team, &draft, Some(note), author).await
}

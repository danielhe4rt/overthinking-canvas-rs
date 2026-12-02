use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::canvases::{DocumentError, Draft, Published, publish};
use crate::models::{Author, Canvas, CanvasVersion, Image};
use crate::support::canvas::{Anchor, TranscriptBlock, frame_ids, imageboards, is_block, plain_text, truncate};

const NOTE_LIMIT: usize = 60;
const BOARD_FRAME_ID: &str = "images";
const BOARD_FRAME_TITLE: &str = "Images";

/// The item an image becomes in an `imageboard`: `src`, `width`, `height`, `caption`, and
/// `points_to` when it has one.
pub fn board_item(image: &Image, caption: &str, points_to: Option<Value>) -> Value {
    let mut item = json!({
        "src": image.url,
        "width": image.width,
        "height": image.height,
        "caption": caption.trim(),
    });
    if let Some(points_to) = points_to {
        item["points_to"] = points_to;
    }

    item
}

/// Publishes a new version, from the latest one, with the item at the end of an image board. The
/// board is the `imageboard` at `target` when that anchor, taken on `base_version`, is located on the
/// latest version; else the first `imageboard` of the canvas; else a new frame `images` with one.
pub async fn attach(
    canvas: &Canvas,
    base_version: &CanvasVersion,
    item: Value,
    target: Option<&str>,
) -> Result<Published, DocumentError> {
    let latest = canvas
        .versions()
        .order_by(CanvasVersion::number.desc())
        .first()
        .await?
        .or_abort(404)?;
    let caption = item.get("caption").and_then(Value::as_str).unwrap_or_default();
    let note = format!("image: {}", truncate(&plain_text(caption), NOTE_LIMIT));

    let mut document = latest.document.clone();
    let board = targeted_board(&document, &base_version.document, target)
        .or_else(|| imageboards(&document).first().map(|(pointer, _)| pointer.clone()));
    match board {
        Some(board) => push_item(&mut document, &board, item),
        None => add_board_frame(&mut document, item),
    }

    let mut draft = Draft::new(document);
    if let Some(transcript) = &latest.transcript {
        let blocks: Vec<TranscriptBlock> = serde_json::from_value(transcript.clone()).map_err(laravel::Error::from)?;
        draft = draft.with_stored_transcript(blocks);
    }

    let team = canvas.owner_team().await?;

    publish(&team, &draft, Some(note), Author::Me).await
}

/// The target, when it points at an `imageboard` that is still in the same frame on `latest`.
fn targeted_board(latest: &Value, base: &Value, target: Option<&str>) -> Option<String> {
    let anchor = Anchor::parse(target?)?;
    let frame_id = anchor.frame_id(base)?;
    let is_board_on_latest = anchor.is_located_in(latest, frame_id) && is_block(anchor.resolve(latest)?, "imageboard");

    is_board_on_latest.then(|| anchor.as_str().to_owned())
}

fn push_item(document: &mut Value, board: &str, item: Value) {
    let items = document
        .pointer_mut(&format!("{board}/items"))
        .and_then(Value::as_array_mut);
    if let Some(items) = items {
        items.push(item);
    }
}

/// Adds the frame `images` (or `images-2`, ...) with an image board holding the item, on a new layout
/// row when the canvas has rows.
fn add_board_frame(document: &mut Value, item: Value) {
    let taken = frame_ids(document);
    let id = std::iter::once(BOARD_FRAME_ID.to_owned())
        .chain((2..).map(|number| format!("{BOARD_FRAME_ID}-{number}")))
        .find(|id| !taken.contains(&id.as_str()))
        .unwrap_or_else(|| BOARD_FRAME_ID.to_owned());

    let frame = json!({
        "id": id,
        "title": BOARD_FRAME_TITLE,
        "body": [{ "type": "imageboard", "items": [item] }],
    });
    if let Some(frames) = document.get_mut("frames").and_then(Value::as_array_mut) {
        frames.push(frame);
    }
    if let Some(rows) = document.pointer_mut("/layout/rows").and_then(Value::as_array_mut) {
        rows.push(json!([id]));
    }
}

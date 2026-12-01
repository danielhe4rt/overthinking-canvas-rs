use laravel::model::create;
use laravel::validation::InvalidInput;

use crate::models::{Canvas, Question};
use crate::support::canvas::Pin;

/// Pins a question on the item that `anchor` points at in version `version` of the canvas,
/// keeping a snapshot of the item. An empty body, or a version or an anchor that doesn't exist,
/// fails as invalid input on that field.
pub async fn ask(
    canvas: &Canvas,
    version: i64,
    anchor: &str,
    body: &str,
    label: Option<&str>,
) -> laravel::Result<Question> {
    let body = body.trim();
    if body.is_empty() {
        return Err(InvalidInput::new().with("body", "The question is empty.").into());
    }

    let Some(asked_on) = canvas.find_version(Some(version)).await? else {
        return Err(InvalidInput::new()
            .with("version", format!("v{version} does not exist in this canvas."))
            .into());
    };

    let Some(pin) = Pin::locate(&asked_on.document, anchor, label) else {
        return Err(InvalidInput::new()
            .with(
                "anchor",
                format!("The anchor \"{anchor}\" does not point to any item of v{version}."),
            )
            .into());
    };

    create!(Question {
        canvas,
        version_number: version,
        anchor: pin.anchor,
        frame_id: pin.frame_id,
        label: pin.label,
        item: pin.item,
        body,
    })
    .await
}

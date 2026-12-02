use laravel::http::UploadedFile;
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::actions::canvases::DocumentError;
use crate::actions::images::{self, UploadError};
use crate::models::{Author, Canvas, Team};
use crate::support::canvas::Anchor;

/// Room for a 20 MB image plus the other fields of the form.
pub const UPLOAD_LIMIT: LimitUploads = LimitUploads::megabytes(21);

#[laravel::input]
#[validate(anyone)]
pub struct NewImage {
    #[validate(required, image, max_kilobytes(20480))]
    pub file: UploadedFile,
    #[validate(required, max_length(500))]
    pub caption: String,
    #[validate(required, min_value(1))]
    pub version: i64,
    #[validate(max_length(2000))]
    pub target: Option<String>,
    #[validate(url, max_length(2000))]
    pub points_to_url: Option<String>,
    #[validate(max_length(2000))]
    pub points_to_anchor: Option<String>,
    #[validate(max_length(120))]
    pub points_to_label: Option<String>,
}

/// Hosts the image on WaifuVault and pins it on an image board of a new version, written by me.
pub async fn store(team: Team, canvas: Canvas, Valid(input): Valid<NewImage>) -> laravel::Result<Redirect> {
    let caption = input.caption.trim();
    if caption.is_empty() {
        return Err(invalid("caption", "The caption is empty."));
    }

    let Some(base_version) = canvas.find_version(Some(input.version)).await? else {
        return Err(invalid(
            "version",
            format!("v{} does not exist in this canvas.", input.version),
        ));
    };
    let points_to = points_to(&input, &base_version.document, base_version.number)?;

    let bytes = input.file.bytes().await?;
    let uploaded = images::upload(&team, bytes, input.file.client_name(), Author::Me)
        .await
        .map_err(|error| match error {
            UploadError::Failed(error) => error,
            refused => invalid("file", refused.to_string()),
        })?;

    let item = images::board_item(&uploaded.image, caption, points_to);
    images::attach(&canvas, &base_version, item, filled(&input.target))
        .await
        .map_err(|error| match error {
            DocumentError::Invalid(errors) => invalid("file", errors.join("; ")),
            DocumentError::Failed(error) => error,
        })?;

    Ok(Redirect::to(format!("/t/{}/c/{}", team.slug, canvas.slug)).with("status", "image added"))
}

/// The `points_to` of the new image: a URL or an anchor that resolves on the version I was on,
/// never both, with the chip label when I gave one.
fn points_to(input: &NewImage, document: &Value, version: i64) -> laravel::Result<Option<Value>> {
    let mut points_to = match (filled(&input.points_to_url), filled(&input.points_to_anchor)) {
        (Some(_), Some(_)) => {
            return Err(invalid(
                "points_to_url",
                "Choose a URL or an item of the canvas, not both.",
            ));
        }
        (Some(url), None) => json!({ "url": url }),
        (None, Some(anchor)) => {
            let resolves = Anchor::parse(anchor).is_some_and(|parsed| parsed.resolve(document).is_some());
            if !resolves {
                return Err(invalid(
                    "points_to_anchor",
                    format!("The anchor \"{anchor}\" does not point to any item of v{version}."),
                ));
            }
            json!({ "anchor": anchor })
        }
        (None, None) => return Ok(None),
    };

    if let Some(label) = filled(&input.points_to_label) {
        points_to["label"] = json!(label);
    }

    Ok(Some(points_to))
}

fn filled(field: &Option<String>) -> Option<&str> {
    field.as_deref().map(str::trim).filter(|text| !text.is_empty())
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    InvalidInput::new().with(field, message.into()).into()
}

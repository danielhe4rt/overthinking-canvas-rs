use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::canvases::{self, ExportUploadError};
use crate::models::Canvas;

#[laravel::input]
#[validate(anyone)]
pub struct NewExportUpload {
    #[validate(required, min_value(1))]
    pub version: i64,
}

/// Hosts the self-contained HTML of a version on the WaifuVault bucket, once per distinct HTML.
pub async fn store(canvas: Canvas, Valid(input): Valid<NewExportUpload>) -> laravel::Result<Redirect> {
    let Some(version) = canvas.find_version(Some(input.version)).await? else {
        return Err(invalid(
            "version",
            format!("v{} does not exist in this canvas.", input.version),
        ));
    };

    let uploaded = canvases::upload_export(&canvas, &version, None)
        .await
        .map_err(|error| match error {
            ExportUploadError::Failed(error) => error,
            readable => invalid("export", readable.to_string()),
        })?;

    Ok(Redirect::back().with("status", format!("export on WaifuVault: {}", uploaded.export.url)))
}

fn invalid(field: &str, message: impl Into<String>) -> laravel::Error {
    InvalidInput::new().with(field, message.into()).into()
}

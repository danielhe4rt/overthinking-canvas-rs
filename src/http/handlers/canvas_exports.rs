use laravel::prelude::*;
use laravel::view::Html;

use crate::actions::canvases::{self, ExportError};
use crate::models::Canvas;

#[laravel::query]
pub struct ExportParams {
    v: Option<i64>,
}

pub async fn show(canvas: Canvas, Query(params): Query<ExportParams>) -> laravel::Result<Response> {
    let version = canvas.find_version(params.v).await?.or_abort(404)?;

    match canvases::export(&canvas, &version).await {
        Ok(html) => Ok(Html::raw(html).into_response()),
        Err(missing @ ExportError::MissingBuild) => {
            Ok((StatusCode::SERVICE_UNAVAILABLE, missing.to_string()).into_response())
        }
        Err(ExportError::Failed(error)) => Err(error),
    }
}

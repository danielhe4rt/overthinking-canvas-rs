use laravel::prelude::*;
use laravel::view::Html;

use crate::actions::canvases::{self, ExportError};
use laravel::auth::Auth;

use crate::http::access;
use crate::models::{Canvas, Team, User};

#[laravel::query]
pub struct ExportParams {
    v: Option<i64>,
    lang: Option<String>,
}

pub async fn show(
    team: Team,
    canvas: Canvas,
    Query(params): Query<ExportParams>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Response> {
    if let Some(refusal) = access::refuse(&team, &auth, &request).await? {
        return Ok(refusal);
    }

    let version = canvas.find_version(params.v).await?.or_abort(404)?;

    match canvases::export(&canvas, &version, params.lang.as_deref()).await {
        Ok(html) => Ok(Html::raw(html).into_response()),
        Err(missing @ ExportError::MissingBuild) => {
            Ok((StatusCode::SERVICE_UNAVAILABLE, missing.to_string()).into_response())
        }
        Err(ExportError::Failed(error)) => Err(error),
    }
}

use std::collections::BTreeMap;

use crate::models::{Canvas, CanvasVersion};
use crate::support::canvas::{EngineAssets, EnginePayload, engine_view};

/// Why a version couldn't be exported.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    /// The engine isn't built, so there is nothing to inline.
    #[error("Rode `npm run build`.")]
    MissingBuild,
    #[error("{0}")]
    Failed(laravel::Error),
}

impl From<laravel::Error> for ExportError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

/// Renders a version as one self-contained HTML file, with the built engine inline, no badges,
/// and no link back to the viewer.
pub async fn export(canvas: &Canvas, version: &CanvasVersion) -> Result<String, ExportError> {
    let assets = EngineAssets::from_build().await.ok_or(ExportError::MissingBuild)?;
    let payload = EnginePayload {
        slug: &canvas.slug,
        version: version.number,
        latest: version.number,
        embed: false,
        document: &version.document,
        transcript: version.transcript.as_ref(),
        badges: BTreeMap::new(),
    };

    let html = engine_view(&version.document, &payload, Some(assets)).render()?;

    Ok(html.into_string())
}

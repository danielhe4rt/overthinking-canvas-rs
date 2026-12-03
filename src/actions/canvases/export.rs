use std::collections::BTreeMap;

use super::labs::exportable_lab_history;
use crate::models::{Canvas, CanvasVersion};
use crate::support::canvas::{EngineAssets, EnginePayload, engine_view, is_lang_code};

/// Why a version couldn't be exported.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    /// The engine isn't built, so there is nothing to inline.
    #[error("Run `npm run build`.")]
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
/// and no link back to the viewer. With `lang`, it opens in that language until the reader picks
/// another.
pub async fn export(canvas: &Canvas, version: &CanvasVersion, lang: Option<&str>) -> Result<String, ExportError> {
    let assets = EngineAssets::from_build().await.ok_or(ExportError::MissingBuild)?;
    let payload = EnginePayload {
        slug: &canvas.slug,
        version: version.number,
        latest: version.number,
        embed: false,
        document: &version.document,
        transcript: version.transcript.as_ref(),
        badges: BTreeMap::new(),
        lang: lang.filter(|lang| is_lang_code(lang)),
        labs: exportable_lab_history(canvas, version).await?,
    };

    let html = engine_view(&version.document, &payload, Some(assets)).render()?;

    Ok(html.into_string())
}

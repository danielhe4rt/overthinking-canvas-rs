use laravel::model::create;
use sha2::{Digest, Sha256};

use crate::actions::canvases::{ExportError, export};
use crate::models::{Canvas, CanvasExport, CanvasVersion};
use crate::support::waifuvault::{self, VaultError};

const HTML_MIME: &str = "text/html";

/// The stored export, and whether it was already there, so nothing was sent to WaifuVault.
#[derive(Clone, Debug)]
pub struct UploadedExport {
    pub export: CanvasExport,
    pub reused: bool,
}

/// Why an export didn't get a URL.
#[derive(Debug, thiserror::Error)]
pub enum ExportUploadError {
    /// The engine isn't built, so there is nothing to export.
    #[error("Run `npm run build`.")]
    MissingBuild,
    /// WaifuVault didn't take the file. The reason is readable.
    #[error("{0}")]
    Vault(String),
    #[error("{0}")]
    Failed(laravel::Error),
}

impl From<ExportError> for ExportUploadError {
    fn from(error: ExportError) -> Self {
        match error {
            ExportError::MissingBuild => Self::MissingBuild,
            ExportError::Failed(error) => Self::Failed(error),
        }
    }
}

impl From<VaultError> for ExportUploadError {
    fn from(error: VaultError) -> Self {
        Self::Vault(error.0)
    }
}

impl From<laravel::Error> for ExportUploadError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

/// Hosts the self-contained HTML of a version on the WaifuVault bucket as `<slug>-v<N>.html`.
/// The same HTML for the same version comes back as it is, without a new upload.
pub async fn upload_export(
    canvas: &Canvas,
    version: &CanvasVersion,
    lang: Option<&str>,
) -> Result<UploadedExport, ExportUploadError> {
    let html = export(canvas, version, lang).await?;
    let sha256 = hex::encode(Sha256::digest(html.as_bytes()));

    let same_export = CanvasExport::canvas_id.eq(canvas.id)
        & CanvasExport::version_number.eq(version.number)
        & CanvasExport::sha256.eq(&sha256);
    if let Some(export) = CanvasExport::first_where(same_export).await? {
        return Ok(UploadedExport { export, reused: true });
    }

    let filename = match lang {
        Some(lang) => format!("{}-v{}-{lang}.html", canvas.slug, version.number),
        None => format!("{}-v{}.html", canvas.slug, version.number),
    };
    let size = html.len() as i64;
    let team = canvas.owner_team().await?;
    let hosted = waifuvault::host(html.into_bytes(), &filename, HTML_MIME, team.bucket()).await?;

    let export = create!(CanvasExport {
        canvas,
        version_number: version.number,
        sha256,
        url: hosted.url,
        token: hosted.token,
        size,
    })
    .await?;

    Ok(UploadedExport { export, reused: false })
}

use std::path::{Path, PathBuf};

use laravel::http::File;
use laravel::prelude::*;

use crate::models::Canvas;

#[laravel::query]
pub struct ThumbnailParams {
    theme: Option<String>,
}

pub async fn show(canvas: Canvas, Query(params): Query<ThumbnailParams>) -> laravel::Result<File> {
    let wants_dark = params.theme.as_deref() == Some("dark");
    let stored = if wants_dark {
        &canvas.thumb_dark_path
    } else {
        &canvas.thumb_path
    };
    let thumbnail = match stored {
        Some(path) => inside_thumbnails(Path::new(path)).await,
        None => None,
    };

    Ok(File::new(thumbnail.or_abort(404)?))
}

/// The file's real path, when it exists and sits in `storage/app/thumbs`.
async fn inside_thumbnails(path: &Path) -> Option<PathBuf> {
    let app = &laravel::config().app;
    let thumbnails = tokio::fs::canonicalize(app.storage_path("app/thumbs")).await.ok()?;
    let file = tokio::fs::canonicalize(app.base_path.join(path)).await.ok()?;

    file.starts_with(&thumbnails).then_some(file)
}

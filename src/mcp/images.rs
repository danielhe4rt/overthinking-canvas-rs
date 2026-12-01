use std::path::Path;

use serde_json::json;

use super::canvases::absolute_path;
use super::tools::{Arguments, ToolFailure, ToolResult};
use crate::actions::images::{self, MAX_IMAGE_BYTES, UploadError};
use crate::models::Author;

/// Hosts a local image on WaifuVault for the agent, without touching any canvas.
pub async fn upload(arguments: &Arguments) -> ToolResult {
    let path = absolute_path("path", &arguments.required_string("path")?)?;
    let Ok(metadata) = tokio::fs::metadata(&path).await else {
        return Err(ToolFailure::refuse(format!("file does not exist: {}", path.display())));
    };
    if !metadata.is_file() {
        return Err(ToolFailure::refuse(format!("not a file: {}", path.display())));
    }
    if metadata.len() > MAX_IMAGE_BYTES as u64 {
        return Err(ToolFailure::refuse(format!(
            "the image is larger than 20 MB: {}",
            path.display()
        )));
    }

    let bytes = tokio::fs::read(&path).await?;
    let uploaded = images::upload(bytes, &file_name(&path), Author::Agent)
        .await
        .map_err(|error| match error {
            UploadError::Failed(error) => ToolFailure::Failed(error),
            refused => ToolFailure::refuse(refused.to_string()),
        })?;
    let image = uploaded.image;

    Ok(json!({
        "url": image.url,
        "width": image.width,
        "height": image.height,
        "sha256": image.sha256,
        "reused": uploaded.reused,
    }))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

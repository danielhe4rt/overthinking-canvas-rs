use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use super::Caller;
use super::canvases::absolute_path;
use super::tools::{Arguments, ToolFailure, ToolResult};
use crate::actions::images::{self, MAX_IMAGE_BYTES, UploadError};
use crate::models::Author;

const MAX_INLINE_BYTES: usize = 10 * 1024 * 1024;

/// Hosts an image on the team's WaifuVault bucket for the agent, without touching any canvas. A
/// local agent may send a path; a remote one sends the bytes as base64.
pub async fn upload(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let (bytes, name) = match arguments.string("data")? {
        Some(data) => inline_image(&data, arguments)?,
        None if caller.local_files => image_file(arguments).await?,
        None => return Err(ToolFailure::refuse("send data (the image as base64) and filename")),
    };

    let uploaded = images::upload(&caller.team, bytes, &name, Author::Agent)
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

fn inline_image(data: &str, arguments: &Arguments) -> Result<(Vec<u8>, String), ToolFailure> {
    let encoded = data.split_once("base64,").map_or(data, |(_, encoded)| encoded);
    let bytes = STANDARD
        .decode(encoded.trim())
        .map_err(|_| ToolFailure::refuse("data is not valid base64"))?;
    if bytes.len() > MAX_INLINE_BYTES {
        return Err(ToolFailure::refuse("the image is larger than 10 MB"));
    }
    let name = arguments.string("filename")?.unwrap_or_else(|| "image".to_owned());

    Ok((bytes, name))
}

async fn image_file(arguments: &Arguments) -> Result<(Vec<u8>, String), ToolFailure> {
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

    Ok((tokio::fs::read(&path).await?, file_name(&path)))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

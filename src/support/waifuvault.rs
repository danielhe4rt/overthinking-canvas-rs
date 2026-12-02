//! The WaifuVault client: one PUT to the configured bucket, read back as `url` and `token`.

use laravel::http::client::{self, Attachment};
use laravel::prelude::*;
use serde_json::Value;

use crate::config::waifuvault::Waifuvault;

const EXCERPT_LIMIT: usize = 200;

/// A file WaifuVault took, with the public URL and the token that manages it.
#[derive(Clone, Debug)]
pub struct Hosted {
    pub url: String,
    pub token: Option<String>,
}

/// WaifuVault didn't take the file. The reason is readable.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct VaultError(pub String);

/// PUTs the file to WaifuVault as the multipart field `file` and reads `url` and `token`.
pub async fn host(bytes: Vec<u8>, filename: &str, mime: &str, bucket: Option<&str>) -> Result<Hosted, VaultError> {
    let address = laravel::config().section::<Waifuvault>().upload_url(bucket);
    let response = client::put(address)
        .attach("file", Attachment::from_data(bytes, filename).mime(mime))
        .accept_json()
        .timeout(60.seconds())
        .await
        .map_err(|error| {
            let reason = match error.is_timeout() {
                true => "WaifuVault did not answer in time",
                false => "could not reach WaifuVault",
            };
            VaultError(reason.to_owned())
        })?;

    if response.failed() {
        return Err(VaultError(format!(
            "WaifuVault answered {}: {}",
            response.status().as_u16(),
            excerpt(&response.text())
        )));
    }

    let body: Value = response.json().map_err(|_| {
        VaultError(format!(
            "WaifuVault answered with something that is not JSON: {}",
            excerpt(&response.text())
        ))
    })?;
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .ok_or_else(|| {
            VaultError(format!(
                "WaifuVault did not return a url: {}",
                excerpt(&body.to_string())
            ))
        })?;
    let token = body.get("token").and_then(Value::as_str).map(str::to_owned);

    Ok(Hosted {
        url: url.to_owned(),
        token,
    })
}

/// How many files a bucket holds, which also proves WaifuVault knows the token.
pub async fn bucket_file_count(bucket: &str) -> Result<usize, VaultError> {
    let address = laravel::config().section::<Waifuvault>().bucket_info_url();
    let response = client::post(address)
        .json(serde_json::json!({ "bucket_token": bucket }))
        .accept_json()
        .timeout(20.seconds())
        .await
        .map_err(|_| VaultError("could not reach WaifuVault".to_owned()))?;

    if response.failed() {
        return Err(VaultError("WaifuVault does not know this bucket.".to_owned()));
    }

    let body: Value = response
        .json()
        .map_err(|_| VaultError("WaifuVault answered with something that is not JSON.".to_owned()))?;
    let is_bucket = body.get("token").and_then(Value::as_str) == Some(bucket);
    if !is_bucket {
        return Err(VaultError("WaifuVault does not know this bucket.".to_owned()));
    }

    Ok(body.get("files").and_then(Value::as_array).map_or(0, Vec::len))
}

fn excerpt(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return "(no body)".to_owned();
    }

    text.chars().take(EXCERPT_LIMIT).collect()
}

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

/// WaifuVault didn't take the file. The reason is readable, in pt-BR.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct VaultError(pub String);

/// PUTs the file to WaifuVault as the multipart field `file` and reads `url` and `token`.
pub async fn host(bytes: Vec<u8>, filename: &str, mime: &str) -> Result<Hosted, VaultError> {
    let address = laravel::config().section::<Waifuvault>().upload_url();
    let response = client::put(address)
        .attach("file", Attachment::from_data(bytes, filename).mime(mime))
        .accept_json()
        .timeout(60.seconds())
        .await
        .map_err(|error| {
            let reason = match error.is_timeout() {
                true => "o WaifuVault não respondeu a tempo",
                false => "não consegui falar com o WaifuVault",
            };
            VaultError(reason.to_owned())
        })?;

    if response.failed() {
        return Err(VaultError(format!(
            "o WaifuVault respondeu {}: {}",
            response.status().as_u16(),
            excerpt(&response.text())
        )));
    }

    let body: Value = response.json().map_err(|_| {
        VaultError(format!(
            "o WaifuVault respondeu algo que não é JSON: {}",
            excerpt(&response.text())
        ))
    })?;
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .ok_or_else(|| VaultError(format!("o WaifuVault não devolveu url: {}", excerpt(&body.to_string()))))?;
    let token = body.get("token").and_then(Value::as_str).map(str::to_owned);

    Ok(Hosted {
        url: url.to_owned(),
        token,
    })
}

fn excerpt(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return "(sem corpo)".to_owned();
    }

    text.chars().take(EXCERPT_LIMIT).collect()
}

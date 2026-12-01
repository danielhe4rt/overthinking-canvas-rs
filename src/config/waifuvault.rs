use laravel::config::Section;

/// Where the canvas images live. With a bucket, every upload lands in it.
#[derive(Debug, Clone, Section)]
pub struct Waifuvault {
    #[env("WAIFUVAULT_URL", default = "https://waifuvault.moe/rest")]
    pub url: String,
    #[env("WAIFUVAULT_BUCKET_ID")]
    pub bucket_id: Option<String>,
}

impl Waifuvault {
    /// The address an upload is PUT to: `{url}/{bucket}`, or `{url}` without a bucket.
    pub fn upload_url(&self) -> String {
        let base = self.url.trim_end_matches('/');
        let bucket = self
            .bucket_id
            .as_deref()
            .map(str::trim)
            .filter(|bucket| !bucket.is_empty());

        match bucket {
            Some(bucket) => format!("{base}/{bucket}"),
            None => base.to_owned(),
        }
    }
}

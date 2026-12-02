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
    /// The address an upload is PUT to: `{url}/{bucket}` with the team's bucket, else the
    /// server's `WAIFUVAULT_BUCKET_ID`, else `{url}` without a bucket.
    pub fn upload_url(&self, team_bucket: Option<&str>) -> String {
        let base = self.url.trim_end_matches('/');
        let server_bucket = self
            .bucket_id
            .as_deref()
            .map(str::trim)
            .filter(|bucket| !bucket.is_empty());
        let bucket = team_bucket.or(server_bucket);

        match bucket {
            Some(bucket) => format!("{base}/{bucket}"),
            None => base.to_owned(),
        }
    }

    /// The address that describes a bucket: `POST {url}/bucket/get` with `bucket_token`.
    pub fn bucket_info_url(&self) -> String {
        format!("{}/bucket/get", self.url.trim_end_matches('/'))
    }
}

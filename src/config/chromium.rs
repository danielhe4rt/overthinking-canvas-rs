use laravel::config::Section;

/// The headless Chromium that takes the canvas screenshots.
#[derive(Debug, Clone, Section)]
pub struct Chromium {
    #[env("CHROMIUM_PATH", default = "/usr/bin/chromium")]
    pub path: String,
}

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use app::actions::canvases::{self, Draft, Published};
use app::actions::teams;
use app::models::{Author, Team, User};
use laravel::model::create;
use serde_json::Value;

/// The URL prefix of the team every test publishes to.
pub const STUDIO: &str = "/t/studio";

/// The partial that both root views include.
pub const THEME_VIEW: (&str, &[u8]) = (
    "resources/views/theme.html",
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/theme.html")),
);

pub fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

/// The stand-up fixture: six frames, with an `actions` block at `/frames/5/body/0`.
pub fn standup() -> Value {
    let raw = std::fs::read_to_string(fixture_path("standup.json")).expect("the fixture exists");

    serde_json::from_str(&raw).expect("the fixture is JSON")
}

/// The team `studio`, owned by `owner@studio.test`, created on first use.
pub async fn studio() -> Team {
    if let Some(team) = Team::first_where(Team::slug.eq("studio")).await.unwrap() {
        return team;
    }

    teams::create_team(&owner().await, "Studio", false).await.unwrap()
}

/// The owner of `studio`.
pub async fn owner() -> User {
    if let Some(user) = User::first_where(User::email.eq("owner@studio.test")).await.unwrap() {
        return user;
    }

    create!(User {
        name: "Studio Owner",
        email: "owner@studio.test",
        password: "password",
    })
    .await
    .unwrap()
}

/// The owner of `studio`, with the team created.
pub async fn member() -> User {
    studio().await;

    owner().await
}

/// The MCP endpoint, once the local agent has a team to work in.
pub async fn mcp_endpoint() -> &'static str {
    studio().await;

    "/api/mcp"
}

pub async fn publish(document: Value) -> Published {
    canvases::publish(&studio().await, &Draft::new(document), None, Author::Agent)
        .await
        .expect("the document publishes")
}

/// A directory under Cargo's temporary directory for integration tests, with `files` written in
/// it. Each file is written to a staging file and renamed into place, so tests that share a
/// directory may run at the same time without reading a half-written file.
pub fn temporary_base_path(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    static STAGING: AtomicUsize = AtomicUsize::new(0);
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);

    for (path, contents) in files {
        let file = base.join(path);
        std::fs::create_dir_all(file.parent().expect("a file has a folder")).expect("the folder can be created");
        let staging = file.with_extension(format!(
            "staging-{}-{}",
            std::process::id(),
            STAGING.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&staging, contents).expect("the staging file can be written");
        std::fs::rename(&staging, &file).expect("the staging file can be moved into place");
    }
    std::fs::create_dir_all(&base).expect("the base path can be created");

    base
}

/// The JSON inside `<script type="application/json" id="canvas-payload">`.
pub fn engine_payload(html: &str) -> Value {
    let opening = r#"<script type="application/json" id="canvas-payload">"#;
    let start = html.find(opening).expect("the page has the payload") + opening.len();
    let length = html[start..].find("</script>").expect("the payload script closes");

    serde_json::from_str(&html[start..start + length]).expect("the payload is JSON")
}

/// A valid RGB PNG of `width` by `height` pixels, all of one `shade`, built by hand: a stored
/// (uncompressed) deflate block keeps it small and dependency free. Keep `width * height` small.
pub fn png(width: u32, height: u32, shade: u8) -> Vec<u8> {
    let row = 1 + 3 * width as usize;
    let mut raw = Vec::with_capacity(row * height as usize);
    for _ in 0..height {
        raw.push(0);
        raw.extend(std::iter::repeat_n(shade, row - 1));
    }

    let length = u16::try_from(raw.len()).expect("a tiny image fits one stored block");
    let mut zlib = vec![0x78, 0x01, 0x01];
    zlib.extend(length.to_le_bytes());
    zlib.extend((!length).to_le_bytes());
    zlib.extend(&raw);
    zlib.extend(adler32(&raw).to_be_bytes());

    let mut header = Vec::new();
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);

    let mut png = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    for (kind, data) in [(b"IHDR", header), (b"IDAT", zlib), (b"IEND", Vec::new())] {
        png.extend((data.len() as u32).to_be_bytes());
        let mut chunk = kind.to_vec();
        chunk.extend(&data);
        png.extend(&chunk);
        png.extend(crc32(&chunk).to_be_bytes());
    }

    png
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }

    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }

    !crc
}

/// Every file of `docs/specs` in this repository, by repo-relative path, as the agent sends them.
pub fn repo_spec_files() -> Vec<app::support::specs::SpecFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    let mut folders = vec![root.join("docs/specs")];

    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("docs/specs can be read") {
            let path = entry.expect("an entry of docs/specs").path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            files.push(app::support::specs::SpecFile {
                path: path.strip_prefix(root).unwrap().to_string_lossy().into_owned(),
                content: std::fs::read_to_string(&path).expect("a spec file is text"),
            });
        }
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));

    files
}

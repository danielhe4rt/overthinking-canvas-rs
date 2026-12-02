use imagesize::ImageType;
use laravel::model::create;
use sha2::{Digest, Sha256};

use crate::models::{Author, Image, Team};
use crate::support::waifuvault::{self, VaultError};

/// The largest image the canvas takes, in bytes.
pub const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;

const FILENAME_LIMIT: usize = 200;

/// The stored image, and whether it was already there, so nothing was sent to WaifuVault.
#[derive(Clone, Debug)]
pub struct Uploaded {
    pub image: Image,
    pub reused: bool,
}

/// Why an image didn't get a URL.
#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    /// The file isn't an image the canvas takes. The reason is readable.
    #[error("{0}")]
    Refused(String),
    /// WaifuVault didn't take the file. The reason is readable.
    #[error("{0}")]
    Vault(String),
    /// Something outside the file failed, such as the database.
    #[error("{0}")]
    Failed(laravel::Error),
}

impl From<VaultError> for UploadError {
    fn from(error: VaultError) -> Self {
        Self::Vault(error.0)
    }
}

impl From<laravel::Error> for UploadError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

/// Hosts an image on WaifuVault and stores it. The type comes from the bytes, never from the
/// name. An image whose SHA-256 is already stored comes back as it is, without a new upload.
pub async fn upload(team: &Team, bytes: Vec<u8>, filename: &str, author: Author) -> Result<Uploaded, UploadError> {
    let format = Format::sniff(&bytes)?;
    let dimensions = imagesize::blob_size(&bytes)
        .map_err(|_| UploadError::Refused("could not read the width and height of the image".to_owned()))?;
    let sha256 = hex::encode(Sha256::digest(&bytes));

    let same_image = Image::team_id.eq(team.id) & Image::sha256.eq(&sha256);
    if let Some(image) = Image::first_where(same_image).await? {
        return Ok(Uploaded { image, reused: true });
    }

    let filename = clean_filename(filename, format);
    let size = bytes.len() as i64;
    let hosted = waifuvault::host(bytes, &filename, format.mime, team.bucket()).await?;

    let image = create!(Image {
        team_id: team.id,
        sha256,
        url: hosted.url,
        token: hosted.token,
        filename,
        mime: format.mime,
        size,
        width: dimensions.width as i64,
        height: dimensions.height as i64,
        uploaded_by: author,
    })
    .await?;

    Ok(Uploaded { image, reused: false })
}

#[derive(Clone, Copy, Debug)]
struct Format {
    mime: &'static str,
    extension: &'static str,
}

impl Format {
    fn sniff(bytes: &[u8]) -> Result<Self, UploadError> {
        if bytes.is_empty() {
            return Err(UploadError::Refused("the file is empty".to_owned()));
        }
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(UploadError::Refused("the image is larger than 20 MB".to_owned()));
        }

        let (mime, extension) = match imagesize::image_type(bytes) {
            Ok(ImageType::Png) => ("image/png", "png"),
            Ok(ImageType::Jpeg) => ("image/jpeg", "jpg"),
            Ok(ImageType::Gif) => ("image/gif", "gif"),
            Ok(ImageType::Webp) => ("image/webp", "webp"),
            _ => {
                return Err(UploadError::Refused(
                    "the file is not a png, jpeg, gif or webp image".to_owned(),
                ));
            }
        };

        Ok(Self { mime, extension })
    }
}

/// The last segment of the name the client gave, without control characters, or `image.<ext>`.
fn clean_filename(filename: &str, format: Format) -> String {
    let last_segment = filename.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last_segment
        .chars()
        .filter(|character| !character.is_control())
        .take(FILENAME_LIMIT)
        .collect();
    let cleaned = cleaned.trim();

    match cleaned.is_empty() {
        true => format!("image.{}", format.extension),
        false => cleaned.to_owned(),
    }
}

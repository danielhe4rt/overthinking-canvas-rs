//! Images on the canvas: hosting them on WaifuVault, once per file, and pinning them on an image board.

mod attach;
mod upload;

pub use attach::{attach, board_item};
pub use upload::{MAX_IMAGE_BYTES, UploadError, Uploaded, upload};

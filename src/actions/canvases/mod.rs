//! What the viewer and the MCP do with canvases. The MCP handler calls these same functions, so a
//! canvas published by the agent and one published by a test go through the same checks.

mod ask;
mod check;
mod export;
mod export_upload;
mod labs;
mod publish;
mod questions;
mod validate;

pub use ask::ask;
pub use check::{CheckResult, Screenshots, check, refresh_thumbnail};
pub use export::{ExportError, export};
pub use export_upload::{ExportUploadError, UploadedExport, upload_export};
pub use labs::{append as append_to_lab, exportable_lab_history, lab_history};
pub use publish::{Published, project_named, publish};
pub use questions::{reopen, reply, resolve};
pub use validate::{DocumentError, Draft, Validation, validate};

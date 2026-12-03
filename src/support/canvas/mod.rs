//! The canvas document: its schema, the checks the schema can't express, anchors into it, how
//! versions differ, its transcript, and the payload the engine reads.

mod anchor;
mod changes;
mod checks;
mod document;
mod labs;
mod page;
mod payload;
mod schema;
mod transcript;
mod translations;

pub use anchor::{Anchor, Pin, frame_title, plain_text, truncate};
pub use changes::FrameChanges;
pub use checks::{broken_references, warnings};
pub use document::{
    PersonSummary, Summary, action_blocks, frame_ids, frames, imageboards, is_block, palette_color, slug,
};
pub use labs::{LabHistory, LabSource, append_to_lab, exportable_lab_ids, lab_histories, lab_ids};
pub use page::{ENGINE_ENTRY, EngineAssets, engine_view};
pub use payload::EnginePayload;
pub use schema::{schema, validate as validate_schema};
pub use transcript::{Transcript, TranscriptBlock, parse_meet};
pub use translations::{DEFAULT_LANG, document_lang, is_lang_code, translatable_pointers};

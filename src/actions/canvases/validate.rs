use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::support::canvas::{self, Transcript, TranscriptBlock};

/// A canvas document on its way in, with the folder its `sources.transcript.file` is relative to.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub document: Value,
    pub base_dir: Option<PathBuf>,
    pub stored_transcript: Option<Vec<TranscriptBlock>>,
    pub inline_transcript: Option<String>,
    /// The version the document was edited from. A publish is refused when it is not the latest.
    pub base_version: Option<i64>,
}

impl Draft {
    /// A document sent inline. Without a base dir, only an absolute transcript path resolves.
    pub fn new(document: Value) -> Self {
        Self {
            document,
            base_dir: None,
            stored_transcript: None,
            inline_transcript: None,
            base_version: None,
        }
    }

    #[must_use]
    pub fn with_base_dir(mut self, base_dir: impl Into<PathBuf>) -> Self {
        self.base_dir = Some(base_dir.into());
        self
    }

    /// Keeps a transcript a version already stored, redacted, instead of reading
    /// `sources.transcript.file` again. The viewer has no folder to read it from.
    #[must_use]
    /// Takes the transcript as text, for an agent on another machine that has no file the
    /// server can read.
    pub fn with_inline_transcript(mut self, raw: String) -> Self {
        self.inline_transcript = Some(raw);
        self
    }

    pub fn with_stored_transcript(mut self, blocks: Vec<TranscriptBlock>) -> Self {
        self.stored_transcript = Some(blocks);
        self
    }

    #[must_use]
    pub fn with_base_version(mut self, number: i64) -> Self {
        self.base_version = Some(number);
        self
    }

    /// Reads a `canvas.json` from disk. Its folder becomes the base dir.
    pub async fn from_file(path: impl AsRef<Path>) -> Result<Self, DocumentError> {
        let path = path.as_ref();
        let raw = tokio::fs::read_to_string(path)
            .await
            .map_err(|error| DocumentError::invalid(format!("could not read {}: {error}", path.display())))?;
        let document = serde_json::from_str(&raw)
            .map_err(|error| DocumentError::invalid(format!("{}: invalid JSON: {error}", path.display())))?;

        Ok(Self {
            document,
            base_dir: path.parent().map(Path::to_path_buf),
            stored_transcript: None,
            inline_transcript: None,
            base_version: None,
        })
    }
}

/// Why a draft didn't become a version.
#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
    /// The document was refused. Each entry is a readable reason that names the field.
    #[error("document refused: {}", .0.join("; "))]
    Invalid(Vec<String>),
    /// Something outside the document failed, such as the database.
    #[error("{0}")]
    Failed(laravel::Error),
}

impl DocumentError {
    fn invalid(reason: String) -> Self {
        Self::Invalid(vec![reason])
    }
}

impl From<laravel::Error> for DocumentError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

/// The verdict on a draft. `errors` block a publish, `warnings` don't.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Validation {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub transcript: Option<Vec<TranscriptBlock>>,
}

impl Validation {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    fn refused(errors: Vec<String>) -> Self {
        Self {
            errors,
            ..Self::default()
        }
    }
}

/// Checks a draft without writing anything: the schema first, then the frame references, then
/// the transcript file. Each stage runs only when the one before it passed, so every error points
/// at something that really is wrong.
pub async fn validate(draft: &Draft) -> Validation {
    let schema_errors = canvas::validate_schema(&draft.document);
    if !schema_errors.is_empty() {
        return Validation::refused(schema_errors);
    }

    let reference_errors = canvas::broken_references(&draft.document);
    if !reference_errors.is_empty() {
        return Validation::refused(reference_errors);
    }

    let transcript = match &draft.stored_transcript {
        Some(blocks) => Some(Transcript {
            blocks: blocks.clone(),
            warnings: Vec::new(),
        }),
        None => {
            let loaded = match &draft.inline_transcript {
                Some(raw) => Transcript::parse(&draft.document, raw).map(Some),
                None => Transcript::load(&draft.document, draft.base_dir.as_deref()).await,
            };
            match loaded {
                Ok(transcript) => transcript,
                Err(error) => return Validation::refused(vec![error]),
            }
        }
    };

    let mut warnings = Vec::new();
    let transcript_warnings = transcript
        .iter()
        .flat_map(|transcript| transcript.warnings.iter().cloned());
    for warning in transcript_warnings.chain(canvas::warnings(&draft.document)) {
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
    }

    Validation {
        errors: Vec::new(),
        warnings,
        transcript: transcript.map(|transcript| transcript.blocks),
    }
}

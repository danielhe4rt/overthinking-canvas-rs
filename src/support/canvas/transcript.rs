use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

static TIMESTAMP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d\d:\d\d:\d\d$").expect("valid regex"));
static SPEAKER_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([^:]{2,60}):\s(.*)$").expect("valid regex"));

const DEFAULT_REDACT_NOTE: &str = "[passage omitted]";

/// One timestamped stretch of a transcript. Each line is `[speaker, text]`, where the speaker is
/// a person id when an alias matched, and empty for a redaction note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptBlock {
    pub t: String,
    pub lines: Vec<(String, String)>,
}

/// A transcript read from `sources.transcript`, with aliases and redactions applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transcript {
    pub blocks: Vec<TranscriptBlock>,
    pub warnings: Vec<String>,
}

impl Transcript {
    /// Reads the document's `sources.transcript.file`, relative to `base_dir`. Returns `Ok(None)`
    /// when the document has no transcript, and a readable error when the file can't be used.
    pub async fn load(document: &Value, base_dir: Option<&Path>) -> Result<Option<Self>, String> {
        if document.pointer("/sources/transcript").is_none() {
            return Ok(None);
        }
        let source = &document["sources"]["transcript"];
        let file = source.get("file").and_then(Value::as_str).unwrap_or_default();
        let path = match base_dir {
            Some(base_dir) => base_dir.join(file),
            None if Path::new(file).is_absolute() => file.into(),
            None => {
                return Err(format!(
                    "sources.transcript.file: \"{file}\" is relative and the document came without base_dir"
                ));
            }
        };

        let raw = tokio::fs::read_to_string(&path)
            .await
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => format!("sources.transcript.file does not exist: {}", path.display()),
                _ => format!("sources.transcript.file: could not read {}: {error}", path.display()),
            })?;

        Self::parse(document, &raw).map(Some)
    }

    /// Parses the raw text of the document's transcript, sent inline instead of as a file, with
    /// the document's aliases and redactions.
    pub fn parse(document: &Value, raw: &str) -> Result<Self, String> {
        let source = document.pointer("/sources/transcript").cloned().unwrap_or(Value::Null);
        let is_json = source.get("format").and_then(Value::as_str) == Some("json");
        let aliases = aliases(document);
        let mut blocks = if is_json {
            parse_json(raw, &aliases)?
        } else {
            parse_meet(raw, &aliases)
        };
        let warnings = redact(&mut blocks, source.get("redact"));

        Ok(Self { blocks, warnings })
    }
}

/// Parses a Google Meet transcript: an `HH:MM:SS` line opens a block, `Name: text` adds a line,
/// and any other line continues the previous one. Lines before the first timestamp are skipped.
pub fn parse_meet(raw: &str, aliases: &HashMap<String, String>) -> Vec<TranscriptBlock> {
    let mut blocks: Vec<TranscriptBlock> = Vec::new();

    for line in raw.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if TIMESTAMP.is_match(line) {
            blocks.push(TranscriptBlock {
                t: line.to_owned(),
                lines: Vec::new(),
            });
            continue;
        }

        let Some(block) = blocks.last_mut() else {
            continue;
        };
        let is_meet_footer = line.starts_with("Transcription ended");
        if line.is_empty() || is_meet_footer {
            continue;
        }

        if let Some(captures) = SPEAKER_LINE.captures(line) {
            let name = &captures[1];
            let speaker = aliases.get(name).map_or(name, String::as_str);
            block.lines.push((speaker.to_owned(), captures[2].to_owned()));
        } else if let Some((_, text)) = block.lines.last_mut() {
            text.push(' ');
            text.push_str(line);
        }
    }

    blocks
}

fn parse_json(raw: &str, aliases: &HashMap<String, String>) -> Result<Vec<TranscriptBlock>, String> {
    let mut blocks: Vec<TranscriptBlock> = serde_json::from_str(raw).map_err(|error| {
        format!("sources.transcript.file: JSON not in the format [{{t, lines: [[speaker, text]]}}]: {error}")
    })?;

    for (speaker, _) in blocks.iter_mut().flat_map(|block| block.lines.iter_mut()) {
        if let Some(id) = aliases.get(speaker.as_str()) {
            speaker.clone_from(id);
        }
    }

    Ok(blocks)
}

/// Replaces, for each rule, the lines from the one containing `from` to the one containing `to`
/// within a single block with one line holding the rule's note. Returns a warning per rule that
/// matched nothing.
fn redact(blocks: &mut [TranscriptBlock], rules: Option<&Value>) -> Vec<String> {
    let mut warnings = Vec::new();

    for rule in rules.and_then(Value::as_array).into_iter().flatten() {
        let text_of = |key: &str| rule.get(key).and_then(Value::as_str).unwrap_or_default();
        let (from, to) = (text_of("from"), text_of("to"));
        let note = rule.get("note").and_then(Value::as_str).unwrap_or(DEFAULT_REDACT_NOTE);

        let redacted = blocks.iter_mut().any(|block| {
            let Some(start) = block.lines.iter().position(|(_, text)| text.contains(from)) else {
                return false;
            };
            let Some(length) = block.lines[start..].iter().position(|(_, text)| text.contains(to)) else {
                return false;
            };

            block
                .lines
                .splice(start..=start + length, [(String::new(), note.to_owned())]);
            true
        });

        if !redacted {
            warnings.push(format!("redact: did not find \"{from}\" … \"{to}\" in the same block"));
        }
    }

    warnings
}

/// Maps every name a person goes by (`name`, `full`, `aliases`) to their id.
fn aliases(document: &Value) -> HashMap<String, String> {
    let mut aliases = HashMap::new();

    for (id, person) in document.get("people").and_then(Value::as_object).into_iter().flatten() {
        let names = ["name", "full"]
            .iter()
            .filter_map(|key| person.get(*key))
            .chain(person.get("aliases").and_then(Value::as_array).into_iter().flatten())
            .filter_map(Value::as_str);

        for name in names {
            aliases.insert(name.to_owned(), id.clone());
        }
    }

    aliases
}

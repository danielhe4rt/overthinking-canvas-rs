use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How much of a scenario or a rule the code does, as the agent found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Implemented,
    Partial,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoverageItem {
    pub status: Coverage,
    pub evidence: Vec<Evidence>,
    pub note: Option<String>,
}

/// A place in the code that backs a coverage status.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub path: String,
    pub line: Option<i64>,
    pub snippet: Option<Snippet>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snippet {
    pub start: i64,
    pub lines: Vec<String>,
}

/// Coverage by anchor: `CNV-01/S2` or `CNV-01/RN-03`.
pub type CoverageMap = BTreeMap<String, CoverageItem>;

/// Reads the `coverage` list the agent sends. Every item that cannot be read is an error that
/// names its position and anchor. A later item for the same anchor replaces the earlier one.
pub fn parse_coverage(value: Option<&Value>) -> Result<CoverageMap, Vec<String>> {
    let items = match value {
        None | Some(Value::Null) => return Ok(CoverageMap::new()),
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(vec![
                "coverage must be a list of { anchor, status, evidence, note }".to_owned(),
            ]);
        }
    };
    let mut coverage = CoverageMap::new();
    let mut errors = Vec::new();

    for (index, item) in items.iter().enumerate() {
        match coverage_item(item) {
            Ok((anchor, item)) => {
                coverage.insert(anchor, item);
            }
            Err(message) => errors.push(format!("coverage {index}: {message}")),
        }
    }

    match errors.is_empty() {
        true => Ok(coverage),
        false => Err(errors),
    }
}

fn coverage_item(item: &Value) -> Result<(String, CoverageItem), String> {
    let anchor = item
        .get("anchor")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|anchor| !anchor.is_empty())
        .ok_or("has no anchor such as CNV-01/S1 or CNV-01/RN-01")?;
    let status = match item.get("status").and_then(Value::as_str) {
        Some("implemented") => Coverage::Implemented,
        Some("partial") => Coverage::Partial,
        Some("missing") => Coverage::Missing,
        other => {
            return Err(format!(
                "{anchor} has the status {}: the status must be implemented, partial or missing",
                other.map_or_else(|| "null".to_owned(), |status| format!("\"{status}\""))
            ));
        }
    };
    let evidence = match item.get("evidence") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(entries)) => entries
            .iter()
            .map(evidence)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                format!("{anchor} has an evidence that is not {{ path, line, snippet: {{ start, lines }} }}")
            })?,
        Some(_) => return Err(format!("{anchor} has evidence that is not a list")),
    };
    let note = item
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .map(str::to_owned);

    Ok((anchor.to_owned(), CoverageItem { status, evidence, note }))
}

fn evidence(entry: &Value) -> Option<Evidence> {
    let path = entry.get("path")?.as_str()?.trim();
    if path.is_empty() {
        return None;
    }
    let line = match entry.get("line") {
        None | Some(Value::Null) => None,
        Some(line) => Some(line.as_i64()?),
    };
    let snippet = match entry.get("snippet") {
        None | Some(Value::Null) => None,
        Some(snippet) => Some(Snippet {
            start: snippet.get("start")?.as_i64()?,
            lines: snippet
                .get("lines")?
                .as_array()?
                .iter()
                .map(|line| line.as_str().map(str::to_owned))
                .collect::<Option<_>>()?,
        }),
    };

    Some(Evidence {
        path: path.to_owned(),
        line,
        snippet,
    })
}

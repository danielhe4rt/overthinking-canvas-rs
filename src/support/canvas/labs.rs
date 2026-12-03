use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::{Map, Value};

use super::document::blocks_of;

const PARTS: [&str; 3] = ["variants", "cases", "runs"];

/// What a version of a lab is, as the history reads it.
#[derive(Clone, Copy, Debug)]
pub struct LabSource<'a> {
    pub version: i64,
    pub author: &'a str,
    pub note: Option<&'a str>,
    pub at: &'a str,
    pub document: &'a Value,
}

/// The versions in which a lab changed, oldest first. A part that stays the same from one version
/// to the next is stored once in `parts`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct LabHistory {
    pub parts: Vec<Value>,
    pub entries: Vec<LabEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LabEntry {
    pub version: i64,
    pub author: String,
    pub note: Option<String>,
    pub at: String,
    pub settings: usize,
    pub variants: Vec<usize>,
    pub cases: Vec<usize>,
    pub runs: Vec<usize>,
}

impl LabEntry {
    fn is_same_lab(&self, other: &Self) -> bool {
        self.settings == other.settings
            && self.variants == other.variants
            && self.cases == other.cases
            && self.runs == other.runs
    }
}

/// The ids of the labs in the document.
pub fn lab_ids(document: &Value) -> Vec<String> {
    blocks_of(document, "agentlab")
        .into_iter()
        .filter_map(|(_, lab)| Some(lab.get("id")?.as_str()?.to_owned()))
        .collect()
}

/// The ids of the labs that may carry their history out of the app, in an export.
pub fn exportable_lab_ids(document: &Value) -> Vec<String> {
    blocks_of(document, "agentlab")
        .into_iter()
        .filter(|(_, lab)| lab.get("export_history").and_then(Value::as_bool) == Some(true))
        .filter_map(|(_, lab)| Some(lab.get("id")?.as_str()?.to_owned()))
        .collect()
}

/// The history of each lab in `ids` through the versions, given oldest first.
pub fn lab_histories(ids: &[String], versions: &[LabSource<'_>]) -> BTreeMap<String, LabHistory> {
    ids.iter().map(|id| (id.clone(), lab_history(id, versions))).collect()
}

fn lab_history(id: &str, versions: &[LabSource<'_>]) -> LabHistory {
    let mut history = LabHistory::default();
    let mut known: HashMap<String, usize> = HashMap::new();
    let mut keep = |value: Value, parts: &mut Vec<Value>| {
        *known.entry(value.to_string()).or_insert_with(|| {
            parts.push(value);
            parts.len() - 1
        })
    };

    for source in versions {
        let Some(lab) = find_lab(source.document, id) else {
            continue;
        };
        let settings = keep(settings_of(lab), &mut history.parts);
        let [variants, cases, runs] = PARTS.map(|part| {
            items(lab, part)
                .iter()
                .map(|item| keep(item.clone(), &mut history.parts))
                .collect::<Vec<_>>()
        });
        let entry = LabEntry {
            version: source.version,
            author: source.author.to_owned(),
            note: source.note.map(str::to_owned),
            at: source.at.to_owned(),
            settings,
            variants,
            cases,
            runs,
        };

        let changed = history.entries.last().is_none_or(|last| !last.is_same_lab(&entry));
        if changed {
            history.entries.push(entry);
        }
    }

    history
}

/// Adds variants, cases, runs, and cutoffs to the lab `id` of the document. An item with the id of
/// one that is already there takes its place, so no pointer into the lab moves. Returns how many
/// items it added or replaced, or why it refused.
pub fn append_to_lab(document: &mut Value, id: &str, additions: &Map<String, Value>) -> Result<usize, String> {
    let known = [&PARTS[..], &["cutoffs"]].concat();
    if let Some(unknown) = additions.keys().find(|key| !known.contains(&key.as_str())) {
        return Err(format!("add.{unknown} does not exist: use {}", known.join(", ")));
    }
    let Some(pointer) = lab_pointer(document, id) else {
        let ids = lab_ids(document);
        return Err(match ids.is_empty() {
            true => "this canvas has no agentlab block: publish one first".to_owned(),
            false => format!("lab \"{id}\" does not exist. Labs of this canvas: {}", ids.join(", ")),
        });
    };
    let lab = document
        .pointer_mut(&pointer)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("lab \"{id}\" is not an object"))?;

    let mut touched = 0;
    for (part, added) in additions {
        let Some(added) = added.as_array() else {
            return Err(format!("add.{part} must be a list"));
        };
        let list = lab.entry(part.clone()).or_insert_with(|| Value::Array(Vec::new()));
        let Some(list) = list.as_array_mut() else {
            return Err(format!("{part} of lab \"{id}\" is not a list"));
        };
        for item in added {
            touched += usize::from(upsert(list, item, part));
        }
    }

    Ok(touched)
}

/// Whether the list changed.
fn upsert(list: &mut Vec<Value>, item: &Value, part: &str) -> bool {
    let keys: &[&str] = if part == "runs" { &["case", "variant"] } else { &["id"] };
    let is_same = |other: &&mut Value| keys.iter().all(|key| other.get(key) == item.get(key));

    match list.iter_mut().find(is_same) {
        Some(current) if current == item => false,
        Some(current) => {
            *current = item.clone();
            true
        }
        None => {
            list.push(item.clone());
            true
        }
    }
}

fn find_lab<'d>(document: &'d Value, id: &str) -> Option<&'d Value> {
    document.pointer(&lab_pointer(document, id)?)
}

fn lab_pointer(document: &Value, id: &str) -> Option<String> {
    blocks_of(document, "agentlab")
        .into_iter()
        .find(|(_, lab)| lab.get("id").and_then(Value::as_str) == Some(id))
        .map(|(pointer, _)| pointer)
}

fn settings_of(lab: &Value) -> Value {
    let mut settings = lab.clone();
    if let Some(fields) = settings.as_object_mut() {
        for part in PARTS {
            fields.remove(part);
        }
    }

    settings
}

fn items<'l>(lab: &'l Value, part: &str) -> &'l [Value] {
    lab.get(part).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

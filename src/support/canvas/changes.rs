use laravel::db;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::document::frames;

/// Which frames a version added, removed, or changed compared with the version before it, by
/// frame id. A first version adds every frame.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct FrameChanges {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<String>,
}

impl FrameChanges {
    pub fn between(previous: Option<&Value>, current: &Value) -> Self {
        let before = previous.map(frames_by_id).unwrap_or_default();
        let after = frames_by_id(current);
        let mut changes = Self::default();
        for (id, frame) in &after {
            match find(&before, id) {
                None => changes.added.push(id.clone()),
                Some(old) if old != *frame => changes.changed.push(id.clone()),
                Some(_) => {}
            }
        }
        for (id, _) in &before {
            if find(&after, id).is_none() {
                changes.removed.push(id.clone());
            }
        }

        changes
    }
}

fn find<'d>(frames: &[(String, &'d Value)], id: &str) -> Option<&'d Value> {
    frames.iter().find(|(other, _)| other == id).map(|(_, frame)| *frame)
}

fn frames_by_id(document: &Value) -> Vec<(String, &Value)> {
    frames(document)
        .iter()
        .filter_map(|frame| Some((frame.get("id")?.as_str()?.to_owned(), frame)))
        .collect()
}

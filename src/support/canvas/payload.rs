use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// What the canvas engine reads from `<script type="application/json" id="canvas-payload">`.
#[derive(Clone, Debug, Serialize)]
pub struct EnginePayload<'a> {
    pub slug: &'a str,
    pub version: i64,
    pub latest: i64,
    pub embed: bool,
    pub document: &'a Value,
    pub transcript: Option<&'a Value>,
    pub badges: BTreeMap<&'a str, usize>,
    /// The language an export opens in, when the reader has not picked one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<&'a str>,
}

impl EnginePayload<'_> {
    /// The payload as JSON that is safe inside a `<script>` element, even when a string in the
    /// document holds `</script>`.
    pub fn to_script_json(&self) -> String {
        serde_json::to_string(self)
            .expect("the engine payload serializes")
            .replace('<', "\\u003c")
    }
}

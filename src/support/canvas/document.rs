use serde::{Deserialize, Serialize};
use serde_json::Value;

const GRAY: &str = "#8b847a";

const PALETTE: [(&str, &str); 12] = [
    ("ink", "#1d1b17"),
    ("red", "#d6453d"),
    ("mint", "#2fae7c"),
    ("navy", "#142447"),
    ("blue", "#3567d6"),
    ("yellow", "#e8c400"),
    ("purple", "#7c5cff"),
    ("orange", "#e57a1f"),
    ("teal", "#109a8a"),
    ("gray", GRAY),
    ("pink", "#e0569b"),
    ("brown", "#8a5a2b"),
];

/// A person of the canvas as the list of canvases shows them: id, full name, and resolved color.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonSummary {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// The fields a schema-valid document gives the `canvases` row.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub date: String,
    pub kind: Option<String>,
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub people: Vec<PersonSummary>,
    pub frame_count: i64,
    pub action_count: i64,
}

impl Summary {
    pub fn of(document: &Value) -> Self {
        let meta = |key: &str| document.pointer(&format!("/meta/{key}")).and_then(Value::as_str);
        let filled = |key: &str| meta(key).filter(|text| !text.is_empty()).map(str::to_owned);

        Self {
            slug: slug(document).unwrap_or_default(),
            title: meta("title").unwrap_or_default().to_owned(),
            summary: meta("summary").unwrap_or_default().to_owned(),
            date: meta("date").unwrap_or_default().to_owned(),
            kind: filled("kind"),
            project: filled("project"),
            tags: strings(document.pointer("/meta/tags")),
            people: people(document),
            frame_count: frames(document).len() as i64,
            action_count: action_count(document) as i64,
        }
    }
}

/// The canvas slug a document publishes to: `{meta.date}-{meta.slug}`.
pub fn slug(document: &Value) -> Option<String> {
    let date = document.pointer("/meta/date")?.as_str()?;
    let slug = document.pointer("/meta/slug")?.as_str()?;

    Some(format!("{date}-{slug}"))
}

pub fn frames(document: &Value) -> &[Value] {
    document
        .get("frames")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

pub fn frame_ids(document: &Value) -> Vec<&str> {
    frames(document)
        .iter()
        .filter_map(|frame| frame.get("id").and_then(Value::as_str))
        .collect()
}

/// Whether `people` declares the id.
pub fn has_person(document: &Value, id: &str) -> bool {
    document.get("people").and_then(|people| people.get(id)).is_some()
}

/// Every block of type `actions`, including those nested in `columns`.
pub fn action_blocks(document: &Value) -> Vec<&Value> {
    let mut blocks = Vec::new();
    for frame in frames(document) {
        visit(frame, &mut |node| {
            if node.get("type").and_then(Value::as_str) == Some("actions") {
                blocks.push(node);
            }
        });
    }

    blocks
}

/// Every `imageboard` block, including those nested in `columns`, with its JSON Pointer, in the
/// order of the frames.
pub fn imageboards(document: &Value) -> Vec<(String, &Value)> {
    blocks_of(document, "imageboard")
}

/// Every block of this type, including those nested in `columns`, with its JSON Pointer, in the
/// order of the frames.
pub fn blocks_of<'d>(document: &'d Value, block_type: &str) -> Vec<(String, &'d Value)> {
    let mut blocks = Vec::new();
    for (index, frame) in frames(document).iter().enumerate() {
        collect_blocks(frame, &format!("/frames/{index}"), block_type, &mut blocks);
    }

    blocks
}

/// Whether the value is a block of this type.
pub fn is_block(value: &Value, block_type: &str) -> bool {
    value.get("type").and_then(Value::as_str) == Some(block_type)
}

fn collect_blocks<'v>(value: &'v Value, pointer: &str, block_type: &str, found: &mut Vec<(String, &'v Value)>) {
    if is_block(value, block_type) {
        found.push((pointer.to_owned(), value));
        return;
    }

    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                let escaped = key.replace('~', "~0").replace('/', "~1");
                collect_blocks(child, &format!("{pointer}/{escaped}"), block_type, found);
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                collect_blocks(item, &format!("{pointer}/{index}"), block_type, found);
            }
        }
        _ => {}
    }
}

/// Calls `visitor` on every object inside `value`, `value` included, depth first.
pub fn visit<'v>(value: &'v Value, visitor: &mut impl FnMut(&'v Value)) {
    match value {
        Value::Object(fields) => {
            visitor(value);
            for child in fields.values() {
                visit(child, visitor);
            }
        }
        Value::Array(items) => {
            for item in items {
                visit(item, visitor);
            }
        }
        _ => {}
    }
}

/// Resolves a palette name or a `#hex` the way the engine does, falling back to gray.
pub fn palette_color(value: &str) -> String {
    if value.is_empty() {
        return GRAY.to_owned();
    }

    PALETTE
        .iter()
        .find(|(name, _)| *name == value)
        .map_or(value, |(_, hex)| hex)
        .to_owned()
}

fn people(document: &Value) -> Vec<PersonSummary> {
    let Some(people) = document.get("people").and_then(Value::as_object) else {
        return Vec::new();
    };

    people
        .iter()
        .map(|(id, person)| {
            let field = |key: &str| person.get(key).and_then(Value::as_str).filter(|text| !text.is_empty());

            PersonSummary {
                id: id.clone(),
                name: field("full").or(field("name")).unwrap_or(id).to_owned(),
                color: palette_color(field("color").unwrap_or_default()),
            }
        })
        .collect()
}

/// Counts the items of every `actions` block that land in one of its owner columns.
fn action_count(document: &Value) -> usize {
    action_blocks(document)
        .into_iter()
        .map(|block| {
            let items = block
                .get("items")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice);
            let owner_of = |item: &Value| item.get("owner").and_then(Value::as_str).unwrap_or("none").to_owned();

            match block.get("owners").and_then(Value::as_array) {
                Some(owners) => items
                    .iter()
                    .filter(|item| owners.iter().any(|owner| owner.as_str() == Some(&owner_of(item))))
                    .count(),
                None => items.len(),
            }
        })
        .sum()
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

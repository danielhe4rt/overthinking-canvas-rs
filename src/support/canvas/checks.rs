use super::translations::{translation_errors, translation_warnings};
use serde_json::Value;

use super::anchor::Anchor;
use super::document::{action_blocks, blocks_of, frame_ids, frames, has_person, imageboards, is_block, visit};

const DASH: char = '\u{2014}';
const POINTS_TO_TARGETS: [&str; 3] = ["frame", "anchor", "url"];
const DECISION_STATUSES: [&str; 7] = [
    "decided",
    "recommended",
    "implicit",
    "conditional",
    "open",
    "superseded",
    "divergent",
];

/// Errors the schema can't express: repeated frame ids; links, tour stops, and layout rows that
/// name a frame that doesn't exist; image `points_to` without exactly one target, or with a frame
/// or an anchor that doesn't exist; and ids inside a block that repeat or point at nothing. Run it
/// on a document that already passed the schema.
pub fn broken_references(document: &Value) -> Vec<String> {
    let ids = frame_ids(document);
    let is_known = |id: &str| ids.contains(&id);
    let mut errors = Vec::new();

    let repeated = later_repeats(&ids);
    if !repeated.is_empty() {
        errors.push(format!("repeated frame ids: {}", unique(repeated).join(", ")));
    }

    for (index, link) in array(document, "links").iter().enumerate() {
        for end in ["from", "to"] {
            let id = link.get(end).and_then(Value::as_str).unwrap_or_default();
            if !is_known(id) {
                errors.push(format!("links[{index}].{end}: frame \"{id}\" does not exist"));
            }
        }
    }

    for (index, stop) in array(document, "tour").iter().enumerate() {
        let id = stop
            .as_str()
            .or_else(|| stop.get("frame").and_then(Value::as_str))
            .unwrap_or_default();
        if !is_known(id) {
            errors.push(format!("tour[{index}]: frame \"{id}\" does not exist"));
        }
    }

    if let Some(rows) = document.pointer("/layout/rows").and_then(Value::as_array) {
        let placed: Vec<&str> = rows
            .iter()
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(Value::as_str)
            .collect();

        for id in placed.iter().filter(|id| !is_known(id)) {
            errors.push(format!("layout.rows: frame \"{id}\" does not exist"));
        }
        for id in ids.iter().filter(|id| !placed.contains(id)) {
            errors.push(format!("layout.rows: frame \"{id}\" is not in any row"));
        }
        for id in later_repeats(&placed) {
            errors.push(format!("layout.rows: frame \"{id}\" is in two rows"));
        }
    }

    for (path, points_to) in image_pointers(document) {
        let targets = POINTS_TO_TARGETS
            .iter()
            .filter(|target| points_to.get(**target).is_some())
            .count();
        if targets != 1 {
            errors.push(format!("{path}: use exactly one of frame, anchor and url"));
            continue;
        }

        if let Some(id) = points_to.get("frame").and_then(Value::as_str)
            && !is_known(id)
        {
            errors.push(format!("{path}.frame: frame \"{id}\" does not exist"));
        }

        if let Some(pointer) = points_to.get("anchor").and_then(Value::as_str) {
            let resolves = Anchor::parse(pointer).is_some_and(|anchor| anchor.resolve(document).is_some());
            if !resolves {
                errors.push(format!("{path}.anchor: \"{pointer}\" does not point to any item"));
            }
        }
    }

    errors.extend(decision_references(document));
    errors.extend(flow_references(document));
    errors.extend(entity_references(document));
    errors.extend(gate_rows(document));
    errors.extend(lab_references(document));
    errors.extend(translation_errors(document));

    errors
}

/// Decision ids that repeat in a block, and `superseded_by` that names no id of the block.
fn decision_references(document: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for (pointer, block) in blocks_of(document, "decisions") {
        let path = shown_path(&pointer);
        let items = items_of(block, "items");
        let ids = field_values(block, "items", "id");

        for id in unique(later_repeats(&ids)) {
            errors.push(format!("{path}: decision id \"{id}\" repeats"));
        }
        for (index, item) in items.iter().enumerate() {
            let Some(target) = item.get("superseded_by").and_then(Value::as_str) else {
                continue;
            };
            if !ids.contains(&target) {
                errors.push(format!(
                    "{path}.items[{index}].superseded_by: decision \"{target}\" does not exist in this block"
                ));
            }
        }
    }

    errors
}

/// Node and group ids that repeat in a flow, edges whose ends name no node, and nodes in a group
/// that the flow doesn't declare.
fn flow_references(document: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for (pointer, block) in blocks_of(document, "flow") {
        let path = shown_path(&pointer);
        let ids = field_values(block, "nodes", "id");
        let groups = field_values(block, "groups", "id");

        for id in unique(later_repeats(&ids)) {
            errors.push(format!("{path}: node id \"{id}\" repeats"));
        }
        for id in unique(later_repeats(&groups)) {
            errors.push(format!("{path}: group id \"{id}\" repeats"));
        }
        for (index, edge) in items_of(block, "edges").iter().enumerate() {
            for end in ["from", "to"] {
                let id = edge.get(end).and_then(Value::as_str).unwrap_or_default();
                if !ids.contains(&id) {
                    errors.push(format!("{path}.edges[{index}].{end}: node \"{id}\" does not exist"));
                }
            }
        }
        for (index, node) in items_of(block, "nodes").iter().enumerate() {
            let Some(group) = node.get("group").and_then(Value::as_str) else {
                continue;
            };
            if !groups.contains(&group) {
                errors.push(format!("{path}.nodes[{index}].group: group \"{group}\" does not exist"));
            }
        }
    }

    errors
}

/// Table and column names that repeat, and relations whose tables or columns don't exist.
fn entity_references(document: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for (pointer, block) in blocks_of(document, "entities") {
        let path = shown_path(&pointer);
        let names = field_values(block, "tables", "name");
        for name in unique(later_repeats(&names)) {
            errors.push(format!("{path}: table \"{name}\" repeats"));
        }

        let tables = items_of(block, "tables");
        for (index, table) in tables.iter().enumerate() {
            let columns = field_values(table, "columns", "name");
            for column in unique(later_repeats(&columns)) {
                errors.push(format!("{path}.tables[{index}]: column \"{column}\" repeats"));
            }
        }

        let columns_of = |name: &str| {
            tables
                .iter()
                .find(|table| table.get("name").and_then(Value::as_str) == Some(name))
                .map(|table| field_values(table, "columns", "name"))
        };
        for (index, relation) in items_of(block, "relations").iter().enumerate() {
            for end in ["from", "to"] {
                let table = relation.get(end).and_then(Value::as_str).unwrap_or_default();
                let Some(columns) = columns_of(table) else {
                    errors.push(format!(
                        "{path}.relations[{index}].{end}: table \"{table}\" does not exist"
                    ));
                    continue;
                };
                let column_key = format!("{end}_column");
                if let Some(column) = relation.get(&column_key).and_then(Value::as_str)
                    && !columns.contains(&column)
                {
                    errors.push(format!(
                        "{path}.relations[{index}].{column_key}: column \"{table}.{column}\" does not exist"
                    ));
                }
            }
        }
    }

    errors
}

/// Gate rows that don't give exactly one state per step.
fn gate_rows(document: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for (pointer, block) in blocks_of(document, "gates") {
        let path = shown_path(&pointer);
        let steps = items_of(block, "steps").len();
        for (index, row) in items_of(block, "rows").iter().enumerate() {
            let states = items_of(row, "states").len();
            if states != steps {
                errors.push(format!(
                    "{path}.rows[{index}].states: {states} states for {steps} steps; give one per step"
                ));
            }
        }
    }

    errors
}

/// Lab ids that repeat in the document, ids that repeat inside a lab, and runs, cutoffs, and values
/// that name something the lab doesn't declare.
fn lab_references(document: &Value) -> Vec<String> {
    let labs = blocks_of(document, "agentlab");
    let lab_ids: Vec<&str> = labs.iter().filter_map(|(_, lab)| lab.get("id")?.as_str()).collect();
    let mut errors: Vec<String> = unique(later_repeats(&lab_ids))
        .into_iter()
        .map(|id| format!("agentlab id \"{id}\" repeats: the history follows this id"))
        .collect();

    for (pointer, lab) in &labs {
        let path = shown_path(pointer);
        let columns = field_values(lab, "columns", "key");
        let cutoffs = field_values(lab, "cutoffs", "id");
        let variants = field_values(lab, "variants", "id");
        let cases = field_values(lab, "cases", "id");
        for (kind, ids) in [
            ("column", &columns),
            ("cutoff", &cutoffs),
            ("variant", &variants),
            ("case", &cases),
        ] {
            for id in unique(later_repeats(ids)) {
                errors.push(format!("{path}: {kind} \"{id}\" repeats"));
            }
        }

        for (index, variant) in items_of(lab, "variants").iter().enumerate() {
            for cutoff in items_of(variant, "cutoffs").iter().filter_map(Value::as_str) {
                if !cutoffs.contains(&cutoff) {
                    errors.push(format!(
                        "{path}.variants[{index}].cutoffs: cutoff \"{cutoff}\" does not exist"
                    ));
                }
            }
        }

        let mut recorded = Vec::new();
        for (index, run) in items_of(lab, "runs").iter().enumerate() {
            let field = |key: &str| run.get(key).and_then(Value::as_str).unwrap_or_default();
            let (case, variant) = (field("case"), field("variant"));
            if !cases.contains(&case) {
                errors.push(format!("{path}.runs[{index}].case: case \"{case}\" does not exist"));
            }
            if !variants.contains(&variant) {
                errors.push(format!(
                    "{path}.runs[{index}].variant: variant \"{variant}\" does not exist"
                ));
            }
            if recorded.contains(&(case, variant)) {
                errors.push(format!(
                    "{path}.runs[{index}]: case \"{case}\" already has a run of variant \"{variant}\""
                ));
            }
            recorded.push((case, variant));

            for (row_index, row) in items_of(run, "rows").iter().enumerate() {
                for cutoff in keys_of(row.get("signals")) {
                    if !cutoffs.contains(&cutoff) {
                        errors.push(format!(
                            "{path}.runs[{index}].rows[{row_index}].signals: cutoff \"{cutoff}\" does not exist"
                        ));
                    }
                }
            }
        }

        for (index, run) in items_of(lab, "runs").iter().enumerate() {
            for key in written_keys(run) {
                if !columns.contains(&key) {
                    errors.push(format!("{path}.runs[{index}]: value \"{key}\" is not in columns"));
                }
            }
        }
        for (index, case) in items_of(lab, "cases").iter().enumerate() {
            let expected = case.pointer("/expected/rows").and_then(Value::as_array);
            for key in expected.into_iter().flatten().flat_map(|row| keys_of(Some(row))) {
                if !columns.contains(&key) {
                    errors.push(format!(
                        "{path}.cases[{index}].expected: value \"{key}\" is not in columns"
                    ));
                }
            }
        }
    }

    errors
}

/// The columns a run can write: in its rows and in the answers to its questions.
fn written_keys(run: &Value) -> Vec<&str> {
    let rows = items_of(run, "rows");
    let row_asks = rows.iter().filter_map(|row| row.get("ask"));
    let options = items_of(run, "asks")
        .iter()
        .chain(row_asks)
        .flat_map(|ask| items_of(ask, "options"));

    rows.iter()
        .chain(options)
        .flat_map(|holder| keys_of(holder.get("values")))
        .collect()
}

/// The document without what agents recorded in a lab: a column named `owner` or `status` there
/// says nothing about the people and the statuses of the canvas.
fn without_lab_recordings(document: &Value) -> Value {
    let mut stripped = document.clone();
    for (pointer, _) in blocks_of(document, "agentlab") {
        if let Some(lab) = stripped.pointer_mut(&pointer).and_then(Value::as_object_mut) {
            lab.remove("runs");
            lab.remove("cases");
        }
    }

    stripped
}

fn keys_of(object: Option<&Value>) -> Vec<&str> {
    object
        .and_then(Value::as_object)
        .map(|fields| fields.keys().map(String::as_str).collect())
        .unwrap_or_default()
}

fn items_of<'b>(block: &'b Value, key: &str) -> &'b [Value] {
    block.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The string `field` of each item in the `key` array of the block.
fn field_values<'b>(block: &'b Value, key: &str, field: &str) -> Vec<&'b str> {
    items_of(block, key)
        .iter()
        .filter_map(|item| item.get(field).and_then(Value::as_str))
        .collect()
}

/// Problems worth fixing that don't block a publish: owners missing from `people`, status keys
/// missing from `statuses`, em dashes in the text, and more than one `actions` block.
pub fn warnings(document: &Value) -> Vec<String> {
    let mut warnings = Vec::new();
    let written_by_hand = without_lab_recordings(document);

    for owner in owners(&written_by_hand) {
        if owner != "none" && !has_person(document, owner) {
            warnings.push(format!("owner \"{owner}\" does not exist in people"));
        }
    }

    for key in unknown_statuses(&written_by_hand) {
        warnings.push(format!("status \"{key}\" is not in statuses: it shows as a gray pill"));
    }

    let dashes = document.to_string().matches(DASH).count();
    if dashes > 0 {
        warnings.push(format!(
            "{dashes} em dash(es) \"{DASH}\" in the text: rewrite without them"
        ));
    }

    let action_blocks = action_blocks(document);
    let has_actions = action_blocks.iter().any(|block| {
        block
            .get("items")
            .and_then(Value::as_array)
            .is_some_and(|items| !items.is_empty())
    });
    if has_actions && action_blocks.len() > 1 {
        warnings.push("more than one actions block: the progress bar and Copy (.md) expect only one".to_owned());
    }

    for (path, item) in image_items(document) {
        let has_size = item.get("width").is_some() && item.get("height").is_some();
        if !has_size {
            warnings.push(format!("{path}: image without width/height: the layout can shift"));
        }
    }

    warnings.extend(translation_warnings(document));

    warnings
}

/// Every image of every `imageboard`, with its path as the schema errors show it.
fn image_items(document: &Value) -> Vec<(String, &Value)> {
    imageboards(document)
        .into_iter()
        .flat_map(|(pointer, board)| {
            let path = shown_path(&pointer);
            board
                .get("items")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
                .map(move |(index, item)| (format!("{path}.items[{index}]"), item))
        })
        .collect()
}

fn image_pointers(document: &Value) -> Vec<(String, &Value)> {
    image_items(document)
        .into_iter()
        .filter_map(|(path, item)| Some((format!("{path}.points_to"), item.get("points_to")?)))
        .collect()
}

/// A JSON Pointer as the schema errors write paths: `/frames/2/body/0` becomes `$.frames[2].body[0]`.
fn shown_path(pointer: &str) -> String {
    let mut path = String::from("$");
    for segment in pointer.split('/').skip(1) {
        let is_index = !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit());
        match is_index {
            true => path.push_str(&format!("[{segment}]")),
            false => path.push_str(&format!(".{}", segment.replace("~1", "/").replace("~0", "~"))),
        }
    }

    path
}

/// Every owner id the frames point at, once each, in the order they appear.
fn owners(document: &Value) -> Vec<&str> {
    let mut owners = Vec::new();

    for frame in frames(document) {
        visit(frame, &mut |node| {
            let owner = node.get("person").or_else(|| node.get("owner")).and_then(Value::as_str);
            owners.extend(owner);

            let is_actions = node.get("type").and_then(Value::as_str) == Some("actions");
            if is_actions {
                let columns = node.get("owners").and_then(Value::as_array).into_iter().flatten();
                owners.extend(columns.filter_map(Value::as_str));
            }
        });
    }

    unique(owners)
}

/// Every status key the frames use that `statuses` doesn't declare, once each. Inside a
/// `decisions` block, the built-in decision states count as declared; `entities` has its own
/// fixed states and is skipped.
fn unknown_statuses(document: &Value) -> Vec<&str> {
    let mut used = Vec::new();
    for frame in frames(document) {
        collect_statuses(frame, false, &mut used);
    }

    let is_declared = |key: &str| {
        document
            .get("statuses")
            .and_then(|statuses| statuses.get(key))
            .is_some()
    };
    let keys = used
        .into_iter()
        .filter(|(key, in_decisions)| !is_declared(key) && !(*in_decisions && DECISION_STATUSES.contains(key)))
        .map(|(key, _)| key)
        .collect();

    unique(keys)
}

fn collect_statuses<'v>(value: &'v Value, in_decisions: bool, used: &mut Vec<(&'v str, bool)>) {
    match value {
        Value::Object(_) if is_block(value, "entities") => {}
        Value::Object(fields) => {
            let in_decisions = in_decisions || is_block(value, "decisions");
            used.extend(
                fields
                    .get("status")
                    .and_then(Value::as_str)
                    .map(|key| (key, in_decisions)),
            );
            for child in fields.values() {
                collect_statuses(child, in_decisions, used);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_statuses(item, in_decisions, used);
            }
        }
        _ => {}
    }
}

fn array<'d>(document: &'d Value, key: &str) -> &'d [Value] {
    document.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The entries that already appeared earlier in the list, as many times as they repeat.
fn later_repeats<'a>(values: &[&'a str]) -> Vec<&'a str> {
    values
        .iter()
        .enumerate()
        .filter(|(index, value)| values[..*index].contains(value))
        .map(|(_, value)| *value)
        .collect()
}

fn unique(values: Vec<&str>) -> Vec<&str> {
    let mut seen = Vec::new();
    for value in values {
        if !seen.contains(&value) {
            seen.push(value);
        }
    }

    seen
}

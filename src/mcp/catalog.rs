//! The schema as the agent reads it: a compact catalog of the blocks and the document's shape,
//! and the full definition of the blocks it is about to use.

use serde_json::{Map, Value, json};

use crate::support::canvas::schema;

const COMMON_DEFINITIONS: [&str; 5] = ["md", "refs", "color", "owner", "date"];
const BLOCK_PREFIX: &str = "#/$defs/block";
const ROOT_DEPTH: usize = 2;

/// Every block with when to use it and its fields (`*` marks the required ones), the shape of the
/// document's root, and the shared definitions.
pub fn compact() -> Value {
    let mut primitives = Vec::new();
    let mut components = Vec::new();
    for (name, definition) in blocks() {
        let entry = json!({
            "type": name,
            "use": definition.get("x-use").and_then(Value::as_str).unwrap_or_default(),
            "fields": field_names(definition),
        });
        match definition.get("x-kind").and_then(Value::as_str) {
            Some("primitive") => primitives.push(entry),
            _ => components.push(entry),
        }
    }

    let definitions: Map<String, Value> = COMMON_DEFINITIONS
        .iter()
        .filter_map(|name| Some((name.to_string(), describe(definition(name)?, 0))))
        .collect();

    json!({
        "primitives": primitives,
        "components": components,
        "document": fields(schema(), ROOT_DEPTH),
        "definitions": definitions,
        "next": "Campos completos, itens e exemplos de um bloco: canvas_catalog { blocks: [\"actions\", \"timeline\"] }.",
    })
}

/// The full definition of each named block (`actions` or `block.actions`), with its internal
/// `$ref`s inlined, except the ones that point back at blocks, and its `examples`.
pub fn definitions(names: &[String]) -> Result<Value, String> {
    let known: Vec<&str> = blocks().map(|(name, _)| name).collect();
    let mut found = Map::new();

    for name in names {
        let name = name.trim().trim_start_matches("block.");
        let Some(block) = definition(&format!("block.{name}")) else {
            return Err(format!("bloco \"{name}\" não existe. Conhecidos: {}", known.join(", ")));
        };
        found.insert(name.to_owned(), inline(block, &mut Vec::new()));
    }

    Ok(Value::Object(found))
}

/// The blocks in the order of the schema's union, by their `type`.
fn blocks() -> impl Iterator<Item = (&'static str, &'static Value)> {
    definition("block")
        .and_then(|union| union.get("oneOf"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|branch| {
            let block = resolve(branch.get("$ref")?.as_str()?)?;
            let name = block.pointer("/properties/type/const")?.as_str()?;
            Some((name, block))
        })
}

fn definition(name: &str) -> Option<&'static Value> {
    schema().get("$defs")?.get(name)
}

fn resolve(reference: &str) -> Option<&'static Value> {
    definition(reference.strip_prefix("#/$defs/")?)
}

fn field_names(object: &Value) -> Vec<String> {
    let required = required(object);
    object
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(name, _)| name)
        .filter(|name| *name != "type")
        .map(|name| match required.contains(&name.as_str()) {
            true => format!("{name}*"),
            false => name.clone(),
        })
        .collect()
}

fn required(object: &Value) -> Vec<&str> {
    object
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Each property of an object as `name` (or `name*` when required) and its description, going
/// `depth` levels into nested objects.
fn fields(object: &Value, depth: usize) -> Map<String, Value> {
    let required = required(object);

    object
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(name, _)| !name.starts_with('$'))
        .map(|(name, property)| {
            let key = match required.contains(&name.as_str()) {
                true => format!("{name}*"),
                false => name.clone(),
            };
            (key, describe(property, depth))
        })
        .collect()
}

/// A property as one line (`type. description`), or, while `depth` allows and it holds an object
/// with fields, as `{ type, description, fields }`.
fn describe(property: &Value, depth: usize) -> Value {
    let label = label(property);
    let description = description(property);
    let nested = (depth > 0).then(|| inner_object(property)).flatten();

    match nested {
        Some(object) => {
            let mut entry = Map::new();
            entry.insert("type".to_owned(), json!(label));
            if let Some(description) = description {
                entry.insert("description".to_owned(), json!(description));
            }
            entry.insert("fields".to_owned(), Value::Object(fields(object, depth - 1)));
            Value::Object(entry)
        }
        None => match description {
            Some(description) => json!(format!("{label}. {description}")),
            None => json!(label),
        },
    }
}

fn description(property: &Value) -> Option<&str> {
    property.get("description").and_then(Value::as_str).or_else(|| {
        let reference = property.get("$ref")?.as_str()?;
        let is_common = COMMON_DEFINITIONS
            .iter()
            .any(|name| reference.ends_with(&format!("/{name}")));
        if is_common {
            return None;
        }
        resolve(reference)?.get("description")?.as_str()
    })
}

/// The object with fields a property leads to: itself, its `$ref`, its array items, or the values
/// of a map. Blocks stay out, since the catalog already lists them.
fn inner_object(property: &Value) -> Option<&Value> {
    let target = match property.get("$ref").and_then(Value::as_str) {
        Some(reference) if reference.starts_with(BLOCK_PREFIX) => return None,
        Some(reference) => resolve(reference)?,
        None => property,
    };

    if target.get("properties").is_some() {
        return Some(target);
    }

    let nested = target
        .get("items")
        .or_else(|| target.get("additionalProperties").filter(|values| values.is_object()))?;

    inner_object(nested)
}

/// A short type: the name of a definition, the values of an enum, `[item]`, `{id: value}`, or the
/// JSON type with its pattern.
fn label(property: &Value) -> String {
    if let Some(reference) = property.get("$ref").and_then(Value::as_str) {
        return reference.trim_start_matches("#/$defs/").to_owned();
    }

    if let Some(values) = property.get("enum").and_then(Value::as_array) {
        return values.iter().map(Value::to_string).collect::<Vec<_>>().join(" | ");
    }

    if let Some(constant) = property.get("const") {
        return constant.to_string();
    }

    if let Some(branches) = property.get("anyOf").and_then(Value::as_array) {
        return branches.iter().map(label).collect::<Vec<_>>().join(" | ");
    }

    match property.get("type").and_then(Value::as_str) {
        Some("array") => format!("[{}]", property.get("items").map(label).unwrap_or_default()),
        Some("object") => match property.get("additionalProperties").filter(|values| values.is_object()) {
            Some(values) => format!("{{id: {}}}", label(values)),
            None => "object".to_owned(),
        },
        Some(kind) => match property.get("pattern").and_then(Value::as_str) {
            Some(pattern) => format!("{kind} {pattern}"),
            None => kind.to_owned(),
        },
        None => "any".to_owned(),
    }
}

/// Copies a schema node with every `$ref` replaced by its target, except references to blocks
/// (they would inline the whole union) and references already being inlined (a cycle).
fn inline(node: &Value, inlining: &mut Vec<String>) -> Value {
    match node {
        Value::Object(fields) => {
            if let Some(reference) = fields.get("$ref").and_then(Value::as_str) {
                let is_block = reference.starts_with(BLOCK_PREFIX);
                let is_cycle = inlining.iter().any(|seen| seen == reference);
                if !is_block
                    && !is_cycle
                    && let Some(target) = resolve(reference)
                {
                    inlining.push(reference.to_owned());
                    let mut resolved = inline(target, inlining);
                    inlining.pop();
                    if let Value::Object(resolved) = &mut resolved {
                        for (key, value) in fields.iter().filter(|(key, _)| *key != "$ref") {
                            resolved.insert(key.clone(), inline(value, inlining));
                        }
                    }
                    return resolved;
                }
            }

            Value::Object(
                fields
                    .iter()
                    .map(|(key, value)| (key.clone(), inline(value, inlining)))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(|item| inline(item, inlining)).collect()),
        other => other.clone(),
    }
}

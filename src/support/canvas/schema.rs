use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../resources/canvas/schema.json"))
        .expect("resources/canvas/schema.json is valid JSON")
});

/// The canvas JSON Schema, embedded from `resources/canvas/schema.json`.
pub fn schema() -> &'static Value {
    &SCHEMA
}

/// Checks a document against the canvas schema and returns every error, in pt-BR, prefixed by the
/// path of the field: `$.frames[0].body[1]: type "banana" desconhecido. Conhecidos: kicker, ...`.
///
/// It covers the subset of JSON Schema the canvas schema uses: `$ref`, `type`, `const`, `enum`,
/// `pattern`, `maxLength`, `minimum`, `maximum`, `minItems`, `maxItems`, `items`, `required`,
/// `properties`, `additionalProperties`, `anyOf`, and `oneOf` with `x-discriminator`.
pub fn validate(document: &Value) -> Vec<String> {
    let mut validator = Validator {
        root: schema(),
        patterns: HashMap::new(),
        errors: Vec::new(),
    };
    validator.check(schema(), document, "$");

    validator.errors
}

struct Validator<'s> {
    root: &'s Value,
    patterns: HashMap<&'s str, Option<Regex>>,
    errors: Vec<String>,
}

impl<'s> Validator<'s> {
    fn check(&mut self, schema: &'s Value, value: &Value, path: &str) {
        if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
            let Some(target) = self.resolve(reference) else {
                self.errors.push(format!("{path}: $ref não resolvido {reference}"));
                return;
            };
            self.check(target, value, path);
        }

        if let Some(key) = schema.get("x-discriminator").and_then(Value::as_str) {
            self.check_discriminated(schema, key, value, path);
            return;
        }

        if let Some(types) = schema.get("type").map(type_names) {
            let has_expected_type = types.iter().any(|expected| matches_type(value, expected));
            if !has_expected_type {
                self.errors
                    .push(format!("{path}: esperado {}, veio {}", types.join("|"), type_of(value)));
                return;
            }
        }

        if let Some(expected) = schema.get("const")
            && value != expected
        {
            self.errors.push(format!("{path}: esperado {expected}"));
        }

        if let Some(allowed) = schema.get("enum").and_then(Value::as_array)
            && !allowed.contains(value)
        {
            let allowed: Vec<String> = allowed.iter().map(shown).collect();
            self.errors
                .push(format!("{path}: \"{}\" fora de [{}]", shown(value), allowed.join(", ")));
        }

        match value {
            Value::String(text) => self.check_string(schema, text, path),
            Value::Number(_) => self.check_number(schema, value, path),
            Value::Array(items) => self.check_array(schema, items, path),
            Value::Object(_) => self.check_object(schema, value, path),
            _ => {}
        }

        if let Some(branches) = schema.get("anyOf").and_then(Value::as_array) {
            let matches_a_branch = branches.iter().any(|branch| self.passes(branch, value, path));
            if !matches_a_branch {
                self.errors.push(format!("{path}: não casa nenhuma das formas aceitas"));
            }
        }
    }

    fn check_discriminated(&mut self, schema: &'s Value, key: &str, value: &Value, path: &str) {
        let branches: Vec<&'s Value> = schema
            .get("oneOf")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|branch| match branch.get("$ref").and_then(Value::as_str) {
                Some(reference) => self.resolve(reference),
                None => Some(branch),
            })
            .collect();
        let tag = value.get(key);
        let matching = branches
            .iter()
            .find(|branch| tag.is_some() && branch_tag(branch, key) == tag);

        let Some(branch) = matching else {
            let known: Vec<String> = branches
                .iter()
                .filter_map(|branch| branch_tag(branch, key))
                .map(shown)
                .collect();
            let tag = tag.map_or_else(|| "undefined".to_owned(), shown);
            self.errors.push(format!(
                "{path}: {key} \"{tag}\" desconhecido. Conhecidos: {}",
                known.join(", ")
            ));
            return;
        };

        self.check(branch, value, path);
    }

    fn check_string(&mut self, schema: &'s Value, text: &str, path: &str) {
        if let Some(pattern) = schema.get("pattern").and_then(Value::as_str)
            && let Some(regex) = self.pattern(pattern)
            && !regex.is_match(text)
        {
            self.errors.push(format!("{path}: não casa {pattern}"));
        }

        if let Some(limit) = schema.get("maxLength").and_then(Value::as_u64)
            && text.chars().count() as u64 > limit
        {
            self.errors.push(format!("{path}: mais de {limit} caracteres"));
        }
    }

    fn check_number(&mut self, schema: &Value, value: &Value, path: &str) {
        let number = value.as_f64().unwrap_or_default();

        if let Some(minimum) = schema.get("minimum")
            && number < minimum.as_f64().unwrap_or(f64::MIN)
        {
            self.errors.push(format!("{path}: menor que {minimum}"));
        }

        if let Some(maximum) = schema.get("maximum")
            && number > maximum.as_f64().unwrap_or(f64::MAX)
        {
            self.errors.push(format!("{path}: maior que {maximum}"));
        }
    }

    fn check_array(&mut self, schema: &'s Value, items: &[Value], path: &str) {
        let count = items.len() as u64;

        if let Some(minimum) = schema.get("minItems").and_then(Value::as_u64)
            && count < minimum
        {
            self.errors.push(format!("{path}: mínimo {minimum} itens"));
        }

        if let Some(maximum) = schema.get("maxItems").and_then(Value::as_u64)
            && count > maximum
        {
            self.errors.push(format!("{path}: máximo {maximum} itens"));
        }

        if let Some(item_schema) = schema.get("items") {
            for (index, item) in items.iter().enumerate() {
                self.check(item_schema, item, &format!("{path}[{index}]"));
            }
        }
    }

    fn check_object(&mut self, schema: &'s Value, value: &Value, path: &str) {
        let Some(fields) = value.as_object() else {
            return;
        };

        for required in schema.get("required").and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = required.as_str()
                && !fields.contains_key(name)
            {
                self.errors.push(format!("{path}: falta \"{name}\""));
            }
        }

        let properties = schema.get("properties").and_then(Value::as_object);
        let additional = schema.get("additionalProperties");

        for (name, child) in fields {
            match (properties.and_then(|properties| properties.get(name)), additional) {
                (Some(property), _) => self.check(property, child, &format!("{path}.{name}")),
                (None, Some(Value::Bool(false))) => {
                    self.errors
                        .push(format!("{path}: campo \"{name}\" não existe no schema"));
                }
                (None, Some(extra @ Value::Object(_))) => self.check(extra, child, &format!("{path}.{name}")),
                (None, _) => {}
            }
        }
    }

    fn passes(&mut self, schema: &'s Value, value: &Value, path: &str) -> bool {
        let before = self.errors.len();
        self.check(schema, value, path);
        let passed = self.errors.len() == before;
        self.errors.truncate(before);

        passed
    }

    fn resolve(&self, reference: &str) -> Option<&'s Value> {
        let pointer = reference.strip_prefix('#')?;

        self.root.pointer(pointer)
    }

    fn pattern(&mut self, pattern: &'s str) -> Option<&Regex> {
        self.patterns
            .entry(pattern)
            .or_insert_with(|| Regex::new(pattern).ok())
            .as_ref()
    }
}

fn branch_tag<'s>(branch: &'s Value, key: &str) -> Option<&'s Value> {
    branch.get("properties")?.get(key)?.get("const")
}

fn type_names(types: &Value) -> Vec<&str> {
    match types {
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        other => other.as_str().into_iter().collect(),
    }
}

fn matches_type(value: &Value, expected: &str) -> bool {
    match expected {
        "number" => value.is_number(),
        other => type_of(value) == other,
    }
}

fn type_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(number) if is_integer(number) => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn is_integer(number: &serde_json::Number) -> bool {
    number.is_i64() || number.is_u64() || number.as_f64().is_some_and(|float| float.fract() == 0.0)
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

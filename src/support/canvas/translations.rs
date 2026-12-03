use std::collections::HashSet;
use std::sync::LazyLock;

use serde_json::{Map, Value};

use super::schema::schema;

pub const DEFAULT_LANG: &str = "pt";
const MISSING_SHOWN: usize = 6;

/// Keys whose strings are ids, dates, enums, links or markup: never text to translate.
const NOT_TEXT: [&str; 31] = [
    "id",
    "type",
    "date",
    "time",
    "start",
    "end",
    "due",
    "until",
    "owner",
    "color",
    "tone",
    "status",
    "refs",
    "src",
    "url",
    "href",
    "from",
    "to",
    "group",
    "frame",
    "anchor",
    "band",
    "lang",
    "person",
    "superseded_by",
    "replaces",
    "from_column",
    "to_column",
    "html",
    "svg",
    "file",
];

/// Keys that hold names or literal words inside one block type: they stay as written.
const KEPT_IN_BLOCK: [(&str, &str); 16] = [
    ("entities", "name"),
    ("entities", "type"),
    ("people", "name"),
    ("quotes", "text"),
    ("agentlab", "case"),
    ("agentlab", "variant"),
    ("agentlab", "key"),
    ("agentlab", "cutoffs"),
    ("agentlab", "messages"),
    ("agentlab", "prompt"),
    ("agentlab", "input"),
    ("agentlab", "output"),
    ("agentlab", "values"),
    ("agentlab", "rows"),
    ("agentlab", "asks"),
    ("agentlab", "reply"),
];

static ENUM_VALUES: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let mut values = HashSet::new();
    collect_enum_values(schema(), &mut values);
    values
});

fn collect_enum_values(node: &Value, values: &mut HashSet<String>) {
    match node {
        Value::Object(map) => {
            for (key, child) in map {
                match (key.as_str(), child) {
                    ("enum", Value::Array(options)) => {
                        values.extend(options.iter().filter_map(Value::as_str).map(str::to_owned));
                    }
                    ("const", Value::String(value)) => {
                        values.insert(value.clone());
                    }
                    ("examples", _) => {}
                    _ => collect_enum_values(child, values),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_enum_values(item, values)),
        _ => {}
    }
}

/// A two-letter lowercase language code, such as `en`.
pub fn is_lang_code(value: &str) -> bool {
    value.len() == 2 && value.bytes().all(|byte| byte.is_ascii_lowercase())
}

pub fn document_lang(document: &Value) -> &str {
    document
        .pointer("/meta/lang")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_LANG)
}

fn translations(document: &Value) -> Vec<(&str, &Map<String, Value>)> {
    document
        .get("translations")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(lang, texts)| Some((lang.as_str(), texts.as_object()?)))
        .collect()
}

/// A language code that is not two letters or repeats the document language, and pointers that do
/// not land on a text of the document.
pub fn translation_errors(document: &Value) -> Vec<String> {
    let own = document_lang(document);
    let mut errors = Vec::new();

    for (lang, texts) in translations(document) {
        let is_code = lang.len() == 2 && lang.bytes().all(|byte| byte.is_ascii_lowercase());
        if !is_code {
            errors.push(format!(
                "translations.{lang}: use a two-letter language code, such as en"
            ));
        }
        if lang == own {
            errors.push(format!(
                "translations.{lang}: {lang} is already the language of the document (meta.lang)"
            ));
        }
        for pointer in texts.keys() {
            let lands_on_text =
                is_translatable_place(pointer) && document.pointer(pointer).is_some_and(Value::is_string);
            if !lands_on_text {
                errors.push(format!(
                    "translations.{lang}[\"{pointer}\"]: the pointer does not point to a text of the document"
                ));
            } else if is_structural(document, pointer) {
                errors.push(format!(
                    "translations.{lang}[\"{pointer}\"]: ids, names and enum values stay as they are in every language"
                ));
            }
        }
    }

    errors
}

/// An id, an enum, a link or a name that other parts of the document refer to: translating it
/// would break the canvas.
fn is_structural(document: &Value, pointer: &str) -> bool {
    let Some((parent, key)) = pointer.rsplit_once('/') else {
        return true;
    };
    let key = key.replace("~1", "/").replace("~0", "~");
    let kept_in_block = block_of(document, parent).is_some_and(|block| KEPT_IN_BLOCK.contains(&(block, key.as_str())));

    NOT_TEXT.contains(&key.as_str()) || kept_in_block
}

fn block_of<'d>(document: &'d Value, pointer: &str) -> Option<&'d str> {
    let mut current = pointer;
    loop {
        let kind = document
            .pointer(current)
            .and_then(|node| node.get("type"))
            .and_then(Value::as_str);
        if kind.is_some() {
            return kind;
        }
        current = current.rsplit_once('/')?.0;
    }
}

/// Texts outside the frames that a reader sees: `(collection, field)`, where the collection is a
/// map or a list of objects.
const ROOT_TEXTS: [(&str, &str); 4] = [
    ("statuses", "label"),
    ("statuses", "text"),
    ("people", "role"),
    ("links", "label"),
];
/// People names may be translated when they describe a role ("Agente do Space"), but they do not
/// count toward the coverage: most names stay as they are.
const META_TEXTS: [&str; 3] = ["title", "summary", "brand"];

fn is_translatable_place(pointer: &str) -> bool {
    let segments: Vec<&str> = pointer.trim_start_matches('/').split('/').collect();
    match segments.as_slice() {
        ["frames", ..] => true,
        ["meta", field] => META_TEXTS.contains(field),
        ["tour", _, "label"] => true,
        ["people", _, "name" | "full"] => true,
        [collection, _, field] => ROOT_TEXTS.contains(&(*collection, *field)),
        _ => false,
    }
}

fn root_pointers(document: &Value) -> Vec<String> {
    let meta = META_TEXTS.iter().map(|field| format!("/meta/{field}"));
    let collections = ROOT_TEXTS
        .iter()
        .chain([("tour", "label")].iter())
        .flat_map(|(collection, field)| {
            let entries: Vec<String> = match document.get(*collection) {
                Some(Value::Object(map)) => map.keys().map(|key| escape(key)).collect(),
                Some(Value::Array(items)) => (0..items.len()).map(|index| index.to_string()).collect(),
                _ => Vec::new(),
            };
            entries
                .into_iter()
                .map(move |entry| format!("/{collection}/{entry}/{field}"))
        });

    meta.chain(collections)
        .filter(|pointer| document.pointer(pointer).and_then(Value::as_str).is_some_and(is_text))
        .collect()
}

/// How much of the text each language covers, with the first pointers that still miss.
pub fn translation_warnings(document: &Value) -> Vec<String> {
    let texts = translatable_pointers(document);

    translations(document)
        .into_iter()
        .filter_map(|(lang, translated)| {
            let missing: Vec<&String> = texts
                .iter()
                .filter(|pointer| !translated.contains_key(*pointer))
                .collect();
            if missing.is_empty() {
                return None;
            }
            let shown: Vec<&str> = missing
                .iter()
                .take(MISSING_SHOWN)
                .map(|pointer| pointer.as_str())
                .collect();
            let more = missing.len().saturating_sub(MISSING_SHOWN);
            let tail = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            Some(format!(
                "translations.{lang}: {} of {} texts translated; they show in {}: {}{tail}",
                texts.len() - missing.len(),
                texts.len(),
                document_lang(document),
                shown.join(", "),
            ))
        })
        .collect()
}

/// Every pointer to a string that a reader sees as text: the title, summary and brand, the labels
/// of statuses, links and tour stops, the roles of people, and the text of the frames, without ids,
/// dates, enum values, code identifiers and literal names.
pub fn translatable_pointers(document: &Value) -> Vec<String> {
    let mut pointers = root_pointers(document);
    if let Some(frames) = document.get("frames").and_then(Value::as_array) {
        for (index, frame) in frames.iter().enumerate() {
            walk(frame, &format!("/frames/{index}"), None, &mut pointers);
        }
    }
    pointers
}

fn walk(node: &Value, pointer: &str, block: Option<&str>, pointers: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            let block = map.get("type").and_then(Value::as_str).or(block);
            for (key, child) in map {
                let is_inline_status = key == "status" && child.is_object();
                let kept = (NOT_TEXT.contains(&key.as_str()) && !is_inline_status)
                    || block.is_some_and(|block| KEPT_IN_BLOCK.contains(&(block, key.as_str())));
                if !kept {
                    walk(child, &format!("{pointer}/{}", escape(key)), block, pointers);
                }
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                walk(item, &format!("{pointer}/{index}"), block, pointers);
            }
        }
        Value::String(text) if is_text(text) => pointers.push(pointer.to_owned()),
        _ => {}
    }
}

fn escape(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// Words a reader reads, not a token: `#1208`, `time_hour`, `3cb3a3ac5`, `94%` and enum values stay
/// as they are in every language.
fn is_text(text: &str) -> bool {
    let trimmed = text.trim();
    let has_letter = trimmed.chars().any(char::is_alphabetic);
    let is_token = !trimmed.contains(char::is_whitespace)
        && trimmed
            .chars()
            .any(|c| c.is_ascii_digit() || "_./#:@`$%{}()[]<>=".contains(c));

    has_letter && !is_token && !ENUM_VALUES.contains(trimmed)
}

use serde_json::Value;

const LABEL_LIMIT: usize = 120;
const LABEL_FIELDS: [&str; 6] = ["title", "label", "name", "text", "quote", "what"];

/// A JSON Pointer (RFC 6901) into a canvas document that starts at a frame, such as
/// `/frames/3/body/1/items/2`. It is how a question remembers the item it was asked about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchor<'a> {
    pointer: &'a str,
    frame_index: usize,
}

impl<'a> Anchor<'a> {
    /// Parses a pointer that starts with `/frames/<index>`. Anything else isn't an anchor.
    pub fn parse(pointer: &'a str) -> Option<Self> {
        let mut segments = pointer.strip_prefix("/frames/")?.split('/');
        let index = segments.next()?;
        let is_plain_index = !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit());
        if !is_plain_index {
            return None;
        }

        Some(Self {
            pointer,
            frame_index: index.parse().ok()?,
        })
    }

    pub fn as_str(&self) -> &'a str {
        self.pointer
    }

    /// The value the anchor points at in the document, if it exists there.
    pub fn resolve<'d>(&self, document: &'d Value) -> Option<&'d Value> {
        document.pointer(self.pointer)
    }

    /// The frame that holds the anchored value.
    pub fn frame<'d>(&self, document: &'d Value) -> Option<&'d Value> {
        document.get("frames")?.get(self.frame_index)
    }

    pub fn frame_id<'d>(&self, document: &'d Value) -> Option<&'d str> {
        self.frame(document)?.get("id")?.as_str()
    }

    /// Whether a question pinned here while it sat in frame `frame_id` shows up in this document:
    /// the pointer still resolves and the frame at that index is still the same frame.
    pub fn is_located_in(&self, document: &Value, frame_id: &str) -> bool {
        self.resolve(document).is_some() && self.frame_id(document) == Some(frame_id)
    }
}

/// A question's anchor checked against the document it was asked on.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub anchor: String,
    pub frame_id: String,
    pub label: String,
    pub item: Value,
}

impl Pin {
    /// Pins an anchor on the document, or `None` when it doesn't resolve there. The label is the
    /// client's when it has text, then the item's own text, then the frame's title.
    pub fn locate(document: &Value, pointer: &str, label: Option<&str>) -> Option<Self> {
        let anchor = Anchor::parse(pointer)?;
        let item = anchor.resolve(document)?;
        let frame = anchor.frame(document)?;
        let frame_id = anchor.frame_id(document)?;

        let label = label
            .map(plain_text)
            .filter(|text| !text.is_empty())
            .or_else(|| item_text(item))
            .unwrap_or_else(|| frame_title(frame));

        Some(Self {
            anchor: pointer.to_owned(),
            frame_id: frame_id.to_owned(),
            label: truncate(&label, LABEL_LIMIT),
            item: item.clone(),
        })
    }
}

/// The frame's title without mini-markdown.
pub fn frame_title(frame: &Value) -> String {
    plain_text(frame.get("title").and_then(Value::as_str).unwrap_or_default())
}

/// Strips the canvas mini-markdown (`**bold**`, `==highlight==`, `~~strike~~`, `` `code` ``,
/// `[label](url)`) and collapses whitespace.
pub fn plain_text(markdown: &str) -> String {
    let mut text = String::with_capacity(markdown.len());
    let mut rest = markdown;

    while let Some(start) = rest.find('[') {
        text.push_str(&rest[..start]);
        let tail = &rest[start..];
        match link_label(tail) {
            Some((label, consumed)) => {
                text.push_str(label);
                rest = &tail[consumed..];
            }
            None => {
                text.push('[');
                rest = &tail[1..];
            }
        }
    }
    text.push_str(rest);

    let text = text
        .replace("**", "")
        .replace("==", "")
        .replace("~~", "")
        .replace('`', "");

    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn item_text(item: &Value) -> Option<String> {
    match item {
        Value::String(text) => Some(plain_text(text)),
        Value::Object(fields) => LABEL_FIELDS
            .iter()
            .filter_map(|field| fields.get(*field)?.as_str())
            .map(plain_text)
            .find(|text| !text.is_empty()),
        Value::Array(items) => items.iter().find_map(item_text),
        _ => None,
    }
    .filter(|text| !text.is_empty())
}

/// Reads `[label](url)` at the start of `text`, returning the label and the bytes it spans.
fn link_label(text: &str) -> Option<(&str, usize)> {
    let close = text.find("](")?;
    let label = &text[1..close];
    if label.is_empty() || label.contains(['[', ']']) {
        return None;
    }

    let url_start = close + 2;
    let url_length = text[url_start..].find(')')?;
    let url = &text[url_start..url_start + url_length];
    let is_link = url.starts_with("http") && !url.contains(char::is_whitespace);

    is_link.then_some((label, url_start + url_length + 1))
}

/// The text cut to `limit` characters, ending in `…` when it was longer.
pub fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }

    let kept: String = text.chars().take(limit - 1).collect();

    format!("{}…", kept.trim_end())
}

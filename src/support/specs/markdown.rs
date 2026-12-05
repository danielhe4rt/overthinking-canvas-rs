use super::dates::history_entry;
use super::{Diagram, HistoryEntry, RoleEntry, RoleRow, Rule};

const SECTIONS: [&str; 6] = ["Why", "Roles", "Rules", "Flow", "Out of scope", "History"];
const OPTIONAL_SECTIONS: [&str; 2] = ["Out of scope", "History"];

/// What `spec.md` holds, with the problems that refuse it.
#[derive(Debug, Default)]
pub struct SpecMarkdown {
    pub id: Option<String>,
    pub title: String,
    pub module: String,
    pub roles: Vec<String>,
    pub depends_on: Vec<String>,
    pub why: String,
    pub role_table: Vec<RoleRow>,
    pub rules: Vec<Rule>,
    pub diagrams: Vec<Diagram>,
    pub out_of_scope: Vec<String>,
    pub history: Vec<HistoryEntry>,
    pub errors: Vec<String>,
}

pub fn parse_spec(text: &str) -> SpecMarkdown {
    let mut spec = SpecMarkdown::default();
    let lines: Vec<&str> = text.lines().collect();

    let Some(body_start) = read_frontmatter(&lines, &mut spec) else {
        spec.errors.push(
            "has no frontmatter: start the file with --- and the fields id, title, module, roles, depends_on"
                .to_owned(),
        );
        return spec;
    };

    let sections = split_sections(&lines[body_start..]);
    check_section_order(&sections, &mut spec.errors);

    for (name, body) in &sections {
        match *name {
            "Why" => spec.why = body.join("\n").trim().to_owned(),
            "Roles" => spec.role_table = table_rows(body).map(role_row).collect(),
            "Rules" => read_rules(body, &mut spec),
            "Flow" => spec.diagrams = diagrams(body),
            "Out of scope" => spec.out_of_scope = list_items(body),
            "History" => read_history(body, &mut spec),
            _ => {}
        }
    }

    let has_flow = sections.iter().any(|(name, _)| *name == "Flow");
    if has_flow && spec.diagrams.is_empty() {
        spec.errors
            .push("has no mermaid diagram: put a ### heading and a ```mermaid fence under ## Flow".to_owned());
    }

    spec
}

/// The rows of `roles.md`: Role, Who, How it is identified.
pub fn parse_roles(text: &str) -> Vec<RoleEntry> {
    let lines: Vec<&str> = text.lines().collect();

    table_rows(&lines)
        .map(|cells| RoleEntry {
            name: cell(&cells, 0),
            who: cell(&cells, 1),
            identified_by: cell(&cells, 2),
        })
        .filter(|role| !role.name.is_empty())
        .collect()
}

/// Reads the fields between the two `---` lines and returns the index of the first body line.
fn read_frontmatter(lines: &[&str], spec: &mut SpecMarkdown) -> Option<usize> {
    let first = lines.iter().position(|line| !line.trim().is_empty())?;
    if lines[first].trim() != "---" {
        return None;
    }
    let closing = lines[first + 1..].iter().position(|line| line.trim() == "---")? + first + 1;

    let mut fields = Vec::new();
    for line in &lines[first + 1..closing] {
        if let Some((key, value)) = line.split_once(':') {
            fields.push((key.trim(), value.trim()));
        }
    }
    let field = |key: &str| fields.iter().find(|(name, _)| *name == key).map(|(_, value)| *value);

    for key in ["id", "title", "module", "roles", "depends_on"] {
        let Some(value) = field(key) else {
            spec.errors.push(format!("the frontmatter has no \"{key}\""));
            continue;
        };
        match key {
            "roles" | "depends_on" => {
                let Some(items) = inline_list(value) else {
                    spec.errors
                        .push(format!("the frontmatter field \"{key}\" must be a list such as [A, B]"));
                    continue;
                };
                match key {
                    "roles" => spec.roles = items,
                    _ => spec.depends_on = items,
                }
            }
            _ if value.is_empty() => spec.errors.push(format!("the frontmatter field \"{key}\" is empty")),
            "id" => spec.id = Some(value.to_owned()),
            "title" => spec.title = value.to_owned(),
            _ => spec.module = value.to_owned(),
        }
    }

    Some(closing + 1)
}

fn inline_list(value: &str) -> Option<Vec<String>> {
    let inner = value.strip_prefix('[')?.strip_suffix(']')?;

    Some(
        inner
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// The `## ` sections of the body, in order, skipping the lines inside code fences.
fn split_sections<'a>(lines: &[&'a str]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut sections: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut in_fence = false;

    for line in lines {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        let heading = (!in_fence).then(|| line.strip_prefix("## ")).flatten();
        match (heading, sections.last_mut()) {
            (Some(name), _) => sections.push((name.trim(), Vec::new())),
            (None, Some((_, body))) => body.push(line),
            (None, None) => {}
        }
    }

    sections
}

fn check_section_order(sections: &[(&str, Vec<&str>)], errors: &mut Vec<String>) {
    let names: Vec<&str> = sections.iter().map(|(name, _)| *name).collect();
    let mut problems = Vec::new();

    for required in SECTIONS.iter().filter(|name| !OPTIONAL_SECTIONS.contains(name)) {
        if !names.contains(required) {
            problems.push(format!("has no section \"## {required}\""));
        }
    }
    for name in &names {
        if !SECTIONS.contains(name) {
            problems.push(format!(
                "has the unknown section \"## {name}\": the sections are Why, Roles, Rules, Flow, Out of scope and History"
            ));
        }
    }
    let expected: Vec<&str> = SECTIONS
        .iter()
        .copied()
        .filter(|name| !OPTIONAL_SECTIONS.contains(name) || names.contains(name))
        .collect();
    if problems.is_empty() && names != expected {
        problems.push(format!(
            "has its sections in the wrong order ({}): write Why, Roles, Rules, Flow, then Out of scope and History",
            names.join(", ")
        ));
    }

    errors.extend(problems);
}

fn read_rules(body: &[&str], spec: &mut SpecMarkdown) {
    for line in body
        .iter()
        .map(|line| line.trim())
        .filter(|line| line.starts_with("- "))
    {
        match rule(line) {
            Some(rule) => spec.rules.push(rule),
            None => spec
                .errors
                .push(format!("has a rule that is not \"- **RN-NN** text\": {line}")),
        }
    }
}

fn read_history(body: &[&str], spec: &mut SpecMarkdown) {
    for line in body
        .iter()
        .map(|line| line.trim())
        .filter(|line| line.starts_with("- "))
    {
        let Some(entry) = history_entry(line) else {
            spec.errors.push(format!(
                "has a history line that is not \"- **YYYY-MM-DD** text\" or \"- **YYYY-MM-DD HH:MM** text\" with a real date: {line}"
            ));
            continue;
        };
        let is_out_of_order = spec
            .history
            .last()
            .is_some_and(|previous| !super::dates::is_not_before(&entry.at, &previous.at));
        if is_out_of_order {
            spec.errors.push(format!(
                "has the history line {} after a later one: write the history in date order",
                entry.at
            ));
        }
        spec.history.push(entry);
    }
}

fn rule(line: &str) -> Option<Rule> {
    let rest = line.strip_prefix("- **")?;
    let (id, text) = rest.split_once("**")?;
    let text = text.trim();
    if !super::is_rule_id(id) || text.is_empty() {
        return None;
    }

    Some(Rule {
        id: id.to_owned(),
        text: text.to_owned(),
    })
}

/// Each `### Kind` under `## Flow` with the first mermaid fence below it.
fn diagrams(body: &[&str]) -> Vec<Diagram> {
    let mut diagrams = Vec::new();
    let mut kind: Option<&str> = None;
    let mut source: Option<Vec<&str>> = None;

    for line in body {
        let trimmed = line.trim();
        match &mut source {
            Some(lines) if trimmed.starts_with("```") => {
                if let Some(kind) = kind.take() {
                    diagrams.push(Diagram {
                        kind: kind.to_owned(),
                        source: lines.join("\n"),
                    });
                }
                source = None;
            }
            Some(lines) => lines.push(line),
            None if trimmed.starts_with("```mermaid") => source = Some(Vec::new()),
            None => {
                if let Some(heading) = line.strip_prefix("### ") {
                    kind = Some(heading.trim());
                }
            }
        }
    }

    diagrams
}

fn list_items(body: &[&str]) -> Vec<String> {
    body.iter()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(|item| item.trim().to_owned())
        .collect()
}

/// The cells of each body row of the first Markdown table, without the header and separator.
fn table_rows(lines: &[&str]) -> impl Iterator<Item = Vec<String>> {
    lines
        .iter()
        .map(|line| line.trim())
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .skip(2)
        .map(cells)
}

fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');

    inner.split('|').map(|cell| cell.trim().to_owned()).collect()
}

fn cell(cells: &[String], index: usize) -> String {
    cells.get(index).cloned().unwrap_or_default()
}

fn role_row(cells: Vec<String>) -> RoleRow {
    let items = |text: String| -> Vec<String> {
        text.split(';')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect()
    };

    RoleRow {
        name: cell(&cells, 0),
        can: items(cell(&cells, 1)),
        cannot: items(cell(&cells, 2)),
    }
}

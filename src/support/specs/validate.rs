use std::collections::BTreeMap;

use super::dates::{FolderDate, folder_date, is_not_before};
use super::feature::{Feature, parse_feature};
use super::markdown::{SpecMarkdown, parse_roles, parse_spec};
use super::{CoverageMap, Spec, SpecDocument, SpecFile, SpecFiles};

const SPEC_FILE: &str = "spec.md";
const FEATURE_FILE: &str = "scenarios.feature";
const ROLES_FILE: &str = "docs/specs/roles.md";
const MIN_SCENARIOS: usize = 3;
const MAX_SCENARIOS: usize = 8;

/// The specs of one check. Any error refuses the check; warnings are stored with it. Each
/// message starts with the file and the spec id it is about.
#[derive(Debug, Default)]
pub struct Parsed {
    pub document: SpecDocument,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Parsed {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

#[derive(Default)]
struct Folder<'a> {
    spec_md: Option<&'a str>,
    feature: Option<&'a str>,
}

pub fn parse(files: &[SpecFile], coverage: &CoverageMap) -> Parsed {
    let mut parsed = Parsed::default();
    let roles_md = files
        .iter()
        .find(|file| normalized(&file.path).ends_with(ROLES_FILE))
        .map(|file| file.content.clone());

    for (folder, files) in spec_folders(files) {
        if let Some(spec) = read_spec(&folder, &files, &mut parsed.errors, &mut parsed.warnings) {
            parsed.document.specs.push(spec);
        }
    }
    if parsed.document.specs.is_empty() && parsed.errors.is_empty() {
        parsed.errors.push(
            "the files have no spec.md: send every docs/specs/<feature>/spec.md and scenarios.feature".to_owned(),
        );
    }
    parsed.document.specs.sort_by(|left, right| left.id.cmp(&right.id));
    parsed.document.roles = roles_md.as_deref().map(parse_roles).unwrap_or_default();
    parsed.document.roles_md = roles_md;

    check_duplicate_ids(&parsed.document, &mut parsed.errors);
    check_roles(&parsed.document, &mut parsed.errors);
    parsed.warnings.extend(warnings(&parsed.document, coverage));

    parsed
}

/// `spec.md` and `scenarios.feature` by the folder that holds them, in path order.
fn spec_folders(files: &[SpecFile]) -> BTreeMap<String, Folder<'_>> {
    let mut folders: BTreeMap<String, Folder<'_>> = BTreeMap::new();

    for file in files {
        let path = normalized(&file.path);
        let Some((folder, name)) = path.rsplit_once('/') else {
            continue;
        };
        if name != SPEC_FILE && name != FEATURE_FILE {
            continue;
        }
        let entry = folders.entry(folder.to_owned()).or_default();
        match name {
            SPEC_FILE => entry.spec_md = Some(&file.content),
            _ => entry.feature = Some(&file.content),
        }
    }

    folders
}

fn read_spec(folder: &str, files: &Folder<'_>, errors: &mut Vec<String>, warnings: &mut Vec<String>) -> Option<Spec> {
    let spec_path = format!("{folder}/{SPEC_FILE}");
    let feature_path = format!("{folder}/{FEATURE_FILE}");
    let markdown = files.spec_md.map(parse_spec);
    let feature = files.feature.map(parse_feature);

    let id = markdown
        .as_ref()
        .and_then(|markdown| markdown.id.clone())
        .or_else(|| feature.as_ref().and_then(|feature| feature.first_tag.clone()))
        .map(|tag| tag.trim_start_matches('@').to_owned())
        .unwrap_or_else(|| "no id".to_owned());

    let (Some(markdown), Some(feature), Some(spec_md), Some(feature_text)) =
        (markdown, feature, files.spec_md, files.feature)
    else {
        errors.push(format!(
            "{folder} ({id}): the folder needs both spec.md and scenarios.feature"
        ));
        return None;
    };

    let before = errors.len();
    errors.extend(
        markdown
            .errors
            .iter()
            .map(|error| format!("{spec_path} ({id}): {error}")),
    );
    errors.extend(
        feature
            .errors
            .iter()
            .map(|error| format!("{feature_path} ({id}): {error}")),
    );
    let expected_tag = format!("@{id}");
    if markdown.id.is_some() && feature.first_tag.as_deref() != Some(expected_tag.as_str()) {
        errors.push(format!(
            "{feature_path} ({id}): the first tag must be {expected_tag}, above Feature:"
        ));
    }
    let created_at = match folder_date(folder) {
        FolderDate::Dated(at) => Some(at),
        FolderDate::Undated => {
            warnings.push(format!(
                "{folder} ({id}): the folder has no date prefix: name it YYYY_MM_DD_HHMMSS_<feature>"
            ));
            None
        }
        FolderDate::Invalid => {
            errors.push(format!(
                "{folder} ({id}): the folder date is not a real date: name it YYYY_MM_DD_HHMMSS_<feature>"
            ));
            None
        }
    };
    if let (Some(created_at), Some(first)) = (&created_at, markdown.history.first())
        && !is_not_before(&first.at, created_at)
    {
        errors.push(format!(
            "{spec_path} ({id}): the history line {} is before the folder date {created_at}",
            first.at
        ));
    }
    if errors.len() > before {
        return None;
    }

    Some(spec(folder, created_at, markdown, feature, spec_md, feature_text))
}

fn spec(
    folder: &str,
    created_at: Option<String>,
    markdown: SpecMarkdown,
    feature: Feature,
    spec_md: &str,
    feature_text: &str,
) -> Spec {
    Spec {
        id: markdown.id.unwrap_or_default(),
        title: markdown.title,
        module: markdown.module,
        folder: folder.to_owned(),
        created_at,
        roles: markdown.roles,
        depends_on: markdown.depends_on,
        why: markdown.why,
        role_table: markdown.role_table,
        rules: markdown.rules,
        diagrams: markdown.diagrams,
        out_of_scope: markdown.out_of_scope,
        history: markdown.history,
        story: feature.story,
        background: feature.background,
        scenarios: feature.scenarios,
        files: SpecFiles {
            spec_md: spec_md.to_owned(),
            feature: feature_text.to_owned(),
        },
    }
}

fn check_duplicate_ids(document: &SpecDocument, errors: &mut Vec<String>) {
    for (index, spec) in document.specs.iter().enumerate() {
        let first = document.specs.iter().position(|other| other.id == spec.id);
        if first == Some(index) {
            continue;
        }
        let first_folder = first
            .map(|first| document.specs[first].folder.as_str())
            .unwrap_or_default();
        errors.push(format!(
            "{}/{SPEC_FILE} ({}): the id is also used by {first_folder}/{SPEC_FILE}",
            spec.folder, spec.id
        ));
    }
}

/// Every role a spec names must be a row of `roles.md`, when the check sends it.
fn check_roles(document: &SpecDocument, errors: &mut Vec<String>) {
    if document.roles_md.is_none() {
        return;
    }
    let known: Vec<&str> = document.roles.iter().map(|role| role.name.as_str()).collect();

    for spec in &document.specs {
        let named = spec.roles.iter().chain(spec.role_table.iter().map(|row| &row.name));
        let mut reported: Vec<&str> = Vec::new();
        for role in named {
            if known.contains(&role.as_str()) || reported.contains(&role.as_str()) {
                continue;
            }
            reported.push(role);
            errors.push(format!(
                "{}/{SPEC_FILE} ({}): the role \"{role}\" is not in roles.md ({})",
                spec.folder,
                spec.id,
                known.join(", ")
            ));
        }
    }
}

fn warnings(document: &SpecDocument, coverage: &CoverageMap) -> Vec<String> {
    let mut warnings = Vec::new();

    for spec in &document.specs {
        let spec_path = format!("{}/{SPEC_FILE}", spec.folder);
        let feature_path = spec.feature_path();
        let count = spec.scenarios.len();
        if !(MIN_SCENARIOS..=MAX_SCENARIOS).contains(&count) {
            warnings.push(format!(
                "{feature_path} ({}): has {count} scenarios; write {MIN_SCENARIOS} to {MAX_SCENARIOS}, or split the spec",
                spec.id
            ));
        }
        for rule in &spec.rules {
            let is_tagged = spec.scenarios.iter().any(|scenario| scenario.rules.contains(&rule.id));
            if !is_tagged {
                warnings.push(format!("{spec_path} ({}): no scenario tags {}", spec.id, rule.id));
            }
        }
        for scenario in &spec.scenarios {
            for rule in &scenario.rules {
                let exists = spec.rules.iter().any(|known| &known.id == rule);
                if !exists {
                    warnings.push(format!(
                        "{feature_path} ({}): @{} tags @{rule}, which is not a rule of the spec",
                        spec.id, scenario.id
                    ));
                }
            }
        }
        for entry in &spec.history {
            for anchor in &entry.refs {
                let exists = spec.scenarios.iter().any(|scenario| &scenario.id == anchor)
                    || spec.rules.iter().any(|rule| &rule.id == anchor);
                if !exists {
                    warnings.push(format!(
                        "{spec_path} ({}): the history line {} cites {anchor}, which the spec no longer has",
                        spec.id, entry.at
                    ));
                }
            }
        }
        for dependency in &spec.depends_on {
            if document.spec(dependency).is_none() {
                warnings.push(format!(
                    "{spec_path} ({}): depends_on {dependency}, which is not in this check",
                    spec.id
                ));
            }
        }
    }

    for anchor in coverage.keys().filter(|anchor| !document.has_anchor(anchor)) {
        let id = anchor.split_once('/').map_or(anchor.as_str(), |(id, _)| id);
        warnings.push(format!(
            "coverage ({id}): the anchor {anchor} does not exist in the specs"
        ));
    }

    warnings
}

fn normalized(path: &str) -> String {
    path.trim().trim_start_matches("./").replace('\\', "/")
}

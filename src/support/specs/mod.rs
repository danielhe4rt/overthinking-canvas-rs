//! The specs of a repository, as the agent sends them: each `docs/specs/<date>_<feature>/` folder
//! with its `spec.md` and `scenarios.feature`, plus `docs/specs/roles.md`. The format is strict on purpose,
//! so the parser reads it line by line and refuses what it cannot place.

mod coverage;
mod dates;
mod feature;
mod markdown;
mod validate;

use serde::{Deserialize, Serialize};

pub use coverage::{Coverage, CoverageItem, CoverageMap, Evidence, Snippet, parse_coverage};
pub use validate::{Parsed, parse};

/// One file of the repository, by its repo-relative path.
#[derive(Clone, Debug, Deserialize)]
pub struct SpecFile {
    pub path: String,
    pub content: String,
}

/// Every spec of one check, in id order, with the roles of the repository.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpecDocument {
    pub specs: Vec<Spec>,
    pub roles: Vec<RoleEntry>,
    pub roles_md: Option<String>,
}

impl SpecDocument {
    pub fn spec(&self, id: &str) -> Option<&Spec> {
        self.specs.iter().find(|spec| spec.id == id)
    }

    pub fn scenario_count(&self) -> usize {
        self.specs.iter().map(|spec| spec.scenarios.len()).sum()
    }

    /// Whether `anchor` names a scenario (`CNV-01/S2`) or a rule (`CNV-01/RN-03`) of this check.
    pub fn has_anchor(&self, anchor: &str) -> bool {
        let Some((id, item)) = anchor.split_once('/') else {
            return false;
        };
        let Some(spec) = self.spec(id) else {
            return false;
        };

        spec.scenarios.iter().any(|scenario| scenario.id == item) || spec.rules.iter().any(|rule| rule.id == item)
    }

    /// The spec and the scenario a scenario anchor names.
    pub fn scenario(&self, anchor: &str) -> Option<(&Spec, &Scenario)> {
        let (id, item) = anchor.split_once('/')?;
        let spec = self.spec(id)?;
        let scenario = spec.scenarios.iter().find(|scenario| scenario.id == item)?;

        Some((spec, scenario))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    pub id: String,
    pub title: String,
    pub module: String,
    pub folder: String,
    /// `2026-12-01T18:14:06`, from the `YYYY_MM_DD_HHMMSS_` prefix of the folder.
    #[serde(default)]
    pub created_at: Option<String>,
    pub roles: Vec<String>,
    pub depends_on: Vec<String>,
    pub why: String,
    pub role_table: Vec<RoleRow>,
    pub rules: Vec<Rule>,
    pub diagrams: Vec<Diagram>,
    pub out_of_scope: Vec<String>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    pub story: Option<Story>,
    pub background: Vec<Step>,
    pub scenarios: Vec<Scenario>,
    pub files: SpecFiles,
}

impl Spec {
    pub fn feature_path(&self) -> String {
        format!("{}/scenarios.feature", self.folder)
    }
}

/// One line of `## History`: the day (`2026-12-01`) or the minute (`2026-12-01T22:17:00`), the
/// text, and the scenario and rule ids it cites.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: String,
    pub text: String,
    pub refs: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoleRow {
    pub name: String,
    pub can: Vec<String>,
    pub cannot: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Diagram {
    pub kind: String,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub in_order_to: String,
    pub as_a: String,
    pub i_want: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub title: String,
    pub rules: Vec<String>,
    pub tags: Vec<String>,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub keyword: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpecFiles {
    pub spec_md: String,
    pub feature: String,
}

/// A row of `roles.md`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoleEntry {
    pub name: String,
    pub who: String,
    pub identified_by: String,
}

/// Whether `anchor` names a scenario: `<spec id>/S<n>`.
pub fn is_scenario_anchor(anchor: &str) -> bool {
    anchor
        .split_once('/')
        .is_some_and(|(id, item)| is_spec_id(id) && is_scenario_id(item))
}

/// `CNV-01`: an upper-case prefix, a dash and a number.
pub fn is_spec_id(id: &str) -> bool {
    let Some((prefix, number)) = id.split_once('-') else {
        return false;
    };

    prefix.starts_with(|first: char| first.is_ascii_uppercase())
        && prefix
            .chars()
            .all(|letter| letter.is_ascii_uppercase() || letter.is_ascii_digit())
        && is_number(number)
}

/// `S4`.
pub fn is_scenario_id(id: &str) -> bool {
    id.strip_prefix('S').is_some_and(is_number)
}

/// `RN-03`.
pub fn is_rule_id(id: &str) -> bool {
    id.strip_prefix("RN-").is_some_and(is_number)
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|digit| digit.is_ascii_digit())
}

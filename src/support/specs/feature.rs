use super::{Scenario, Step, Story, is_rule_id, is_scenario_id};

const STEP_KEYWORDS: [&str; 5] = ["Given", "When", "Then", "And", "But"];

/// What `scenarios.feature` holds, with the problems that refuse it.
#[derive(Debug, Default)]
pub struct Feature {
    pub first_tag: Option<String>,
    pub title: Option<String>,
    pub story: Option<Story>,
    pub background: Vec<Step>,
    pub scenarios: Vec<Scenario>,
    pub errors: Vec<String>,
}

#[derive(PartialEq)]
enum Block {
    Header,
    Background,
    Scenario,
}

pub fn parse_feature(text: &str) -> Feature {
    let mut feature = Feature::default();
    let mut pending_tags: Vec<String> = Vec::new();
    let mut story = (None, None, None);
    let mut block = Block::Header;
    let mut in_doc_string = false;

    for line in text.lines().map(str::trim) {
        if line.starts_with("\"\"\"") {
            in_doc_string = !in_doc_string;
            append_to_last_step(&mut feature, &block, line);
            continue;
        }
        if in_doc_string || line.starts_with('|') {
            append_to_last_step(&mut feature, &block, line);
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with('@') {
            pending_tags.extend(line.split_whitespace().map(str::to_owned));
        } else if let Some(title) = line.strip_prefix("Feature:") {
            feature.first_tag = pending_tags.first().cloned();
            feature.title = Some(title.trim().to_owned());
            pending_tags.clear();
        } else if line.starts_with("Background:") {
            block = Block::Background;
        } else if let Some(title) = scenario_title(line) {
            block = Block::Scenario;
            let scenario = scenario(title, std::mem::take(&mut pending_tags), &mut feature.errors);
            feature.scenarios.push(scenario);
        } else if line.starts_with("Examples:") {
            push_step(&mut feature, &block, "Examples", "");
        } else if let Some((keyword, rest)) = step(line) {
            push_step(&mut feature, &block, keyword, rest);
        } else if block == Block::Header {
            read_story_line(line, &mut story);
        }
    }

    if feature.title.is_none() {
        feature.errors.push("has no \"Feature:\" line".to_owned());
    }
    feature.story = match story {
        (Some(in_order_to), Some(as_a), Some(i_want)) => Some(Story {
            in_order_to,
            as_a,
            i_want,
        }),
        _ => None,
    };
    check_duplicate_scenarios(&mut feature);

    feature
}

fn scenario_title(line: &str) -> Option<&str> {
    line.strip_prefix("Scenario Outline:")
        .or_else(|| line.strip_prefix("Scenario:"))
        .map(str::trim)
}

fn scenario(title: &str, tags: Vec<String>, errors: &mut Vec<String>) -> Scenario {
    let mut scenario = Scenario {
        title: title.to_owned(),
        ..Scenario::default()
    };

    for tag in tags {
        let name = tag.trim_start_matches('@');
        match name {
            _ if is_scenario_id(name) && scenario.id.is_empty() => scenario.id = name.to_owned(),
            _ if is_rule_id(name) => scenario.rules.push(name.to_owned()),
            _ => scenario.tags.push(tag),
        }
    }
    if scenario.id.is_empty() {
        errors.push(format!("the scenario \"{title}\" has no @S<n> tag"));
    }

    scenario
}

fn step(line: &str) -> Option<(&str, &str)> {
    let (keyword, rest) = line.split_once(' ')?;

    STEP_KEYWORDS.contains(&keyword).then(|| (keyword, rest.trim()))
}

fn push_step(feature: &mut Feature, block: &Block, keyword: &str, text: &str) {
    let step = Step {
        keyword: keyword.to_owned(),
        text: text.to_owned(),
    };

    match block {
        Block::Header => {}
        Block::Background => feature.background.push(step),
        Block::Scenario => {
            if let Some(scenario) = feature.scenarios.last_mut() {
                scenario.steps.push(step);
            }
        }
    }
}

/// A table row or a doc string line belongs to the step above it.
fn append_to_last_step(feature: &mut Feature, block: &Block, line: &str) {
    let steps = match block {
        Block::Header => return,
        Block::Background => &mut feature.background,
        Block::Scenario => match feature.scenarios.last_mut() {
            Some(scenario) => &mut scenario.steps,
            None => return,
        },
    };
    let Some(step) = steps.last_mut() else {
        return;
    };

    if !step.text.is_empty() {
        step.text.push('\n');
    }
    step.text.push_str(line);
}

fn read_story_line(line: &str, story: &mut (Option<String>, Option<String>, Option<String>)) {
    let rest = |prefix: &str| line.strip_prefix(prefix).map(|rest| rest.trim().to_owned());

    if let Some(text) = rest("In order to ") {
        story.0 = Some(text);
    } else if let Some(text) = rest("As an ").or_else(|| rest("As a ")).or_else(|| rest("As the ")) {
        story.1 = Some(text);
    } else if let Some(text) = rest("I want ") {
        story.2 = Some(text);
    }
}

fn check_duplicate_scenarios(feature: &mut Feature) {
    let mut seen: Vec<&str> = Vec::new();
    let mut duplicates: Vec<String> = Vec::new();

    for scenario in feature.scenarios.iter().filter(|scenario| !scenario.id.is_empty()) {
        if seen.contains(&scenario.id.as_str()) && !duplicates.contains(&scenario.id) {
            duplicates.push(scenario.id.clone());
        }
        seen.push(&scenario.id);
    }

    for id in duplicates {
        feature
            .errors
            .push(format!("has @{id} on more than one scenario: each @S<n> is used once"));
    }
}

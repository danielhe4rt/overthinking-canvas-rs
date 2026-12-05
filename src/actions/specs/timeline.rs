use serde::Serialize;

use crate::models::{DecisionEventKind, OutReason, SpecCheck, SpecDecisionEvent, SpecProduct, User, Verdict};
use crate::support::specs::Coverage;

/// How a product got where it is on one repo: the specs of `check` by their folder date and
/// history, every check of that repo, and every change of a decision of the product.
#[derive(Debug, Serialize)]
pub struct Timeline {
    pub events: Vec<TimelineEvent>,
    /// The ids of the specs whose folder has no date.
    pub undated: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineKind {
    Created,
    Changed,
    Checked,
    Decided,
    Cleared,
    Answered,
}

/// `at` is a repo time without offset (`2026-12-01T18:14:06`, `2026-12-01T22:17` or a day) for
/// `created` and `changed`, and an instant with offset for the rest. The page sorts them.
#[derive(Debug, Serialize)]
pub struct TimelineEvent {
    pub at: String,
    pub kind: TimelineKind,
    pub spec: Option<String>,
    pub anchor: Option<String>,
    pub text: Option<String>,
    pub refs: Vec<String>,
    pub verdict: Option<Verdict>,
    pub reason: Option<OutReason>,
    pub by: Option<String>,
    pub check: Option<CheckSummary>,
}

#[derive(Debug, Serialize)]
pub struct CheckSummary {
    pub id: i64,
    pub commit: String,
    pub implemented: usize,
    pub partial: usize,
    pub missing: usize,
}

impl TimelineEvent {
    fn new(at: String, kind: TimelineKind) -> Self {
        Self {
            at,
            kind,
            spec: None,
            anchor: None,
            text: None,
            refs: Vec::new(),
            verdict: None,
            reason: None,
            by: None,
            check: None,
        }
    }
}

pub async fn timeline(product: &SpecProduct, check: &SpecCheck) -> laravel::Result<Timeline> {
    let mut events = Vec::new();
    let mut undated = Vec::new();

    for spec in &check.document.0.specs {
        let Some(created_at) = &spec.created_at else {
            undated.push(spec.id.clone());
            continue;
        };
        events.push(TimelineEvent {
            spec: Some(spec.id.clone()),
            ..TimelineEvent::new(created_at.clone(), TimelineKind::Created)
        });
        for (index, entry) in spec.history.iter().enumerate() {
            let is_creation = index == 0 && created_at.starts_with(&entry.at);
            if is_creation {
                continue;
            }
            events.push(TimelineEvent {
                spec: Some(spec.id.clone()),
                text: Some(entry.text.clone()),
                refs: entry.refs.clone(),
                ..TimelineEvent::new(entry.at.clone(), TimelineKind::Changed)
            });
        }
    }

    let checks = product
        .checks()
        .filter(SpecCheck::repo.eq(check.repo.as_str()))
        .order_by(SpecCheck::id.asc())
        .get()
        .await?;
    for past in checks {
        events.push(TimelineEvent {
            check: Some(summary(&past)),
            ..TimelineEvent::new(instant(past.created_at), TimelineKind::Checked)
        });
    }

    let decisions = product
        .decision_events()
        .order_by(SpecDecisionEvent::id.asc())
        .get()
        .await?;
    let names = user_names(&decisions).await?;
    for event in decisions {
        let kind = match event.kind {
            DecisionEventKind::Decided => TimelineKind::Decided,
            DecisionEventKind::Cleared => TimelineKind::Cleared,
            DecisionEventKind::Answered => TimelineKind::Answered,
        };
        let by = event
            .user_id
            .and_then(|id| names.iter().find(|(user_id, _)| *user_id == id))
            .map(|(_, name)| name.clone());
        events.push(TimelineEvent {
            spec: event.anchor.split_once('/').map(|(id, _)| id.to_owned()),
            anchor: Some(event.anchor),
            text: event.note,
            verdict: event.verdict,
            reason: event.reason,
            by,
            ..TimelineEvent::new(instant(event.created_at), kind)
        });
    }

    Ok(Timeline { events, undated })
}

/// The coverage of a check, counted over its scenarios only.
fn summary(check: &SpecCheck) -> CheckSummary {
    let mut summary = CheckSummary {
        id: check.id,
        commit: check.commit.clone(),
        implemented: 0,
        partial: 0,
        missing: 0,
    };
    let scenarios = check.coverage.0.iter().filter(|(anchor, _)| anchor.contains("/S"));
    for (_, item) in scenarios {
        match item.status {
            Coverage::Implemented => summary.implemented += 1,
            Coverage::Partial => summary.partial += 1,
            Coverage::Missing => summary.missing += 1,
        }
    }

    summary
}

async fn user_names(events: &[SpecDecisionEvent]) -> laravel::Result<Vec<(i64, String)>> {
    let mut ids: Vec<i64> = events.iter().filter_map(|event| event.user_id).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let users = User::query().filter(User::id.is_in(ids)).get().await?;

    Ok(users.into_iter().map(|user| (user.id, user.name)).collect())
}

fn instant(timestamp: laravel::time::Timestamp) -> String {
    match serde_json::to_value(timestamp) {
        Ok(serde_json::Value::String(text)) => text,
        _ => String::new(),
    }
}

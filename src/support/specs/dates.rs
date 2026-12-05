//! Dates of a spec: the `YYYY_MM_DD_HHMMSS_` prefix of its folder, as a Laravel migration has,
//! and the bold date of each `## History` line.

use super::{HistoryEntry, is_rule_id};

/// What the last segment of a spec folder says about its date.
#[derive(Debug, PartialEq)]
pub enum FolderDate {
    /// `2026-12-01T18:14:06`
    Dated(String),
    Undated,
    Invalid,
}

pub fn folder_date(folder: &str) -> FolderDate {
    let name = folder.rsplit('/').next().unwrap_or(folder);
    let starts_with_year =
        name.len() > 5 && name[..4].bytes().all(|byte| byte.is_ascii_digit()) && name.as_bytes()[4] == b'_';
    if !starts_with_year {
        return FolderDate::Undated;
    }

    let parts: Vec<&str> = name.splitn(5, '_').collect();
    let [year, month, day, time, slug] = parts[..] else {
        return FolderDate::Invalid;
    };
    let is_time = time.len() == 6 && time.bytes().all(|byte| byte.is_ascii_digit());
    if !is_time || slug.is_empty() {
        return FolderDate::Invalid;
    }
    let (hour, minute, second) = (&time[0..2], &time[2..4], &time[4..6]);

    match timestamp(year, month, day, Some((hour, minute, second))) {
        Some(at) => FolderDate::Dated(at),
        None => FolderDate::Invalid,
    }
}

/// `- **2026-12-01** text` or `- **2026-12-01 22:17** text`. The `S<n>` and `RN-NN` tokens of
/// the text, ranges such as `S1-S8` included, are the anchors it touched.
pub fn history_entry(line: &str) -> Option<HistoryEntry> {
    let rest = line.strip_prefix("- **")?;
    let (date, text) = rest.split_once("**")?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }

    let (day, time) = match date.trim().split_once(' ') {
        Some((day, time)) => (day, Some(time.trim())),
        None => (date.trim(), None),
    };
    let [year, month, day] = day.split('-').collect::<Vec<_>>()[..] else {
        return None;
    };
    let at = match time {
        None => timestamp(year, month, day, None)?,
        Some(time) => {
            let (hour, minute) = time.split_once(':')?;
            let at = timestamp(year, month, day, Some((hour, minute, "00")))?;
            at[..at.len() - 3].to_owned()
        }
    };

    Some(HistoryEntry {
        at,
        text: text.to_owned(),
        refs: refs(text),
    })
}

/// Whether `later` is not before `earlier`, compared at the precision of the shorter one: a day
/// by day, a minute by minute.
pub fn is_not_before(later: &str, earlier: &str) -> bool {
    let precision = later.len().min(earlier.len());

    later[..precision] >= earlier[..precision]
}

fn refs(text: &str) -> Vec<String> {
    let mut refs: Vec<String> = Vec::new();
    let tokens = text
        .split(|character: char| character.is_whitespace() || matches!(character, ',' | '.' | ';' | '(' | ')'))
        .filter(|token| !token.is_empty());

    for token in tokens {
        let found = match scenario_range(token) {
            Some(range) => range,
            None if is_scenario_id(token) || is_rule_id(token) => vec![token.to_owned()],
            None => continue,
        };
        for anchor in found {
            if !refs.contains(&anchor) {
                refs.push(anchor);
            }
        }
    }

    refs
}

fn is_scenario_id(token: &str) -> bool {
    token
        .strip_prefix('S')
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
}

fn scenario_range(token: &str) -> Option<Vec<String>> {
    let (first, last) = token.split_once('-')?;
    if !is_scenario_id(first) || !is_scenario_id(last) {
        return None;
    }
    let first: usize = first[1..].parse().ok()?;
    let last: usize = last[1..].parse().ok()?;
    if first > last || last - first > 50 {
        return None;
    }

    Some((first..=last).map(|number| format!("S{number}")).collect())
}

fn timestamp(year: &str, month: &str, day: &str, time: Option<(&str, &str, &str)>) -> Option<String> {
    let number = |text: &str, digits: usize| -> Option<u32> {
        (text.len() == digits && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse().ok())
            .flatten()
    };
    let (y, m, d) = (number(year, 4)?, number(month, 2)?, number(day, 2)?);
    let is_leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in_month = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return None,
    };
    if d == 0 || d > days_in_month {
        return None;
    }

    let Some((hour, minute, second)) = time else {
        return Some(format!("{year}-{month}-{day}"));
    };
    let (h, mi, s) = (number(hour, 2)?, number(minute, 2)?, number(second, 2)?);
    if h > 23 || mi > 59 || s > 59 {
        return None;
    }

    Some(format!("{year}-{month}-{day}T{hour}:{minute}:{second}"))
}

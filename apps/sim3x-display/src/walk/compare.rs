//! How two walks differ, or a walk and a list of what is asked for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::error::WalkError;

/// The columns that say what was pressed.
const KEY: [&str; 3] = ["place", "gesture", "name"];
/// The columns that say what came of it.
const RESULT: [&str; 2] = ["verdict", "to"];

/// What came of each thing pressed; nothing in a list of what is asked for.
type Results = BTreeMap<String, Option<String>>;

/// How the second of two tables differs from the first.
pub(super) fn files_blocking([old, new]: &[PathBuf; 2]) -> Result<Vec<String>, WalkError> {
    let read = |path: &Path| {
        let text = std::fs::read_to_string(path).map_err(WalkError::file(path))?;
        results(&text).map_err(|column| WalkError::Column {
            path: path.to_owned(),
            column,
        })
    };
    Ok(differences(&read(old)?, &read(new)?))
}

/// Reads a table, or tells which column it lacks.
pub(super) fn results(text: &str) -> Result<Results, &'static str> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = |column: &str| head.iter().position(|name| *name == column);
    let mut key = Vec::new();
    for column in KEY {
        key.push(at(column).ok_or(column)?);
    }
    let result: Option<Vec<usize>> = RESULT.iter().map(|column| at(column)).collect();
    let rows = lines.filter(|line| !line.trim().is_empty()).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        let joined = |columns: &[usize]| {
            let cells = columns.iter().map(|at| cells.get(*at).copied());
            let cells: Vec<&str> = cells.map(Option::unwrap_or_default).collect();
            cells.join(" | ")
        };
        (joined(&key), result.as_deref().map(joined))
    });
    Ok(rows.collect())
}

/// A line for each thing that is in one table alone, or came to something else.
pub(super) fn differences(old: &Results, new: &Results) -> Vec<String> {
    let gone = old.keys().filter(|key| !new.contains_key(*key));
    let gone = gone.map(|key| format!("only in the first: {key}"));
    let other = new
        .iter()
        .filter_map(|(key, now)| match (old.get(key), now) {
            (None, _) => Some(format!("only in the second: {key}")),
            (Some(Some(before)), Some(now)) if before != now => {
                Some(format!("differs: {key}: {before} -> {now}"))
            }
            _ => None,
        });
    gone.chain(other).collect()
}

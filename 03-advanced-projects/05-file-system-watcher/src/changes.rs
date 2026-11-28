use crate::Snapshot;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    Added(PathBuf),
    Modified(PathBuf),
    Removed(PathBuf),
}

pub fn changes(before: &Snapshot, after: &Snapshot) -> Vec<Change> {
    after
        .0
        .iter()
        .filter_map(|(path, new)| match before.0.get(path) {
            None => Some(Change::Added(path.clone())),
            Some(old) if old.bytes != new.bytes => Some(Change::Modified(path.clone())),
            Some(_) => None,
        })
        .collect()
}

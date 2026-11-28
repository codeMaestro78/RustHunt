use crate::words;
use std::collections::BTreeMap;

pub fn ranked(text: &str) -> Vec<(String, usize)> {
    let mut counts = BTreeMap::new();
    for word in words(text) {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by(|(left, n), (right, m)| m.cmp(n).then_with(|| right.cmp(left)));
    rows
}

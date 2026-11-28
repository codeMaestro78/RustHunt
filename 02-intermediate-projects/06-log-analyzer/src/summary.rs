use crate::record::{Level, parse};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub struct Stats<'a> {
    pub count: usize,
    pub latest: u64,
    pub message: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub usize);

pub fn analyze(text: &str, since: u64) -> Result<BTreeMap<&str, Stats<'_>>, Error> {
    let mut result = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        let event = parse(line).ok_or(Error(index + 1))?;
        if event.level != Level::Error || event.stamp <= since {
            continue;
        }
        let stats = result.entry(event.service).or_insert(Stats {
            count: 0,
            latest: event.stamp,
            message: event.message,
        });
        stats.count += 1;
    }
    Ok(result)
}

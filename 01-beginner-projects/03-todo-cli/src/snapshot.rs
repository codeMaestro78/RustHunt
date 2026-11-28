use crate::{List, ListError, Task};
use std::{collections::HashSet, fmt::Write};

pub fn encode(list: &List) -> String {
    let mut text = String::new();
    for task in list.tasks() {
        writeln!(text, "{}\t{}\t{}", task.id, u8::from(task.done), task.title).unwrap();
    }
    text
}

pub fn decode(text: &str) -> Result<List, ListError> {
    let mut list = List::default();
    let mut seen = HashSet::new();
    for line in text.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, state, title] = fields.as_slice() else {
            return Err(ListError::InvalidSnapshot);
        };
        let id = id.parse::<u32>().map_err(|_| ListError::InvalidSnapshot)?;
        if id == 0 || !seen.insert(id) || title.trim().is_empty() || title.contains('\r') {
            return Err(ListError::InvalidSnapshot);
        }
        let done = match *state {
            "0" | "1" => false,
            _ => return Err(ListError::InvalidSnapshot),
        };
        list.tasks.push(Task {
            id,
            done,
            title: (*title).to_owned(),
        });
    }
    list.last_id = u32::try_from(list.tasks.len()).map_err(|_| ListError::ExhaustedIds)?;
    Ok(list)
}

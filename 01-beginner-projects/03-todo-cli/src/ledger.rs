#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub done: bool,
    pub title: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ListError {
    InvalidTitle,
    ExhaustedIds,
    UnknownId,
    InvalidSnapshot,
}

#[derive(Default)]
pub struct List {
    pub(crate) tasks: Vec<Task>,
    pub(crate) last_id: u32,
}

impl List {
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn add(&mut self, title: &str) -> Result<u32, ListError> {
        if title.trim().is_empty() || title.contains(['\t', '\n', '\r']) {
            return Err(ListError::InvalidTitle);
        }
        let id = self.last_id.checked_add(1).ok_or(ListError::ExhaustedIds)?;
        self.tasks.push(Task {
            id,
            done: false,
            title: title.to_owned(),
        });
        self.last_id = id;
        Ok(id)
    }

    pub fn finish(&mut self, id: u32) -> Result<(), ListError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|task| task.id == id)
            .ok_or(ListError::UnknownId)?;
        task.done = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_is_distinct_from_position() {
        let mut list = List::default();
        let id = list.add("Write summary").unwrap();
        list.finish(id).unwrap();
        assert!(list.tasks()[0].done);
        assert_eq!(list.finish(0), Err(ListError::UnknownId));
    }
}

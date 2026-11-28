use crate::{Error, Student};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Roster(BTreeMap<u32, Student>);

impl Roster {
    pub fn enroll(&mut self, id: u32, name: &str) -> Result<(), Error> {
        if name.trim().is_empty() {
            return Err(Error::EmptyName);
        }
        let previous = self.0.insert(
            id,
            Student {
                name: name.trim().into(),
                grades: Vec::new(),
            },
        );
        if previous.is_some() {
            return Err(Error::DuplicateId);
        }
        Ok(())
    }

    pub fn grade(&mut self, id: u32, score: u8) -> Result<(), Error> {
        if score > 100 {
            return Err(Error::InvalidScore);
        }
        self.0
            .get_mut(&id)
            .ok_or(Error::UnknownId)?
            .grades
            .push(score);
        Ok(())
    }

    pub fn student(&self, id: u32) -> Option<&Student> {
        self.0.get(&id)
    }
}

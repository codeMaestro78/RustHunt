use crate::journal::{self, Change, Error};
use std::{
    collections::BTreeMap,
    io::{BufRead, Write},
};

#[derive(Debug, Default)]
pub struct Database {
    entries: BTreeMap<String, String>,
}

impl Database {
    pub fn read(source: impl BufRead) -> Result<Self, Error> {
        let mut database = Self::default();
        for transaction in journal::read(source) {
            for change in transaction? {
                if let Change::Set { .. } = change {
                    database.apply(&change);
                }
            }
        }
        Ok(database)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn commit(
        &mut self,
        changes: &[Change],
        destination: &mut impl Write,
    ) -> Result<(), Error> {
        for change in changes {
            self.apply(change);
        }
        journal::append(destination, changes)
    }

    fn apply(&mut self, change: &Change) {
        match change {
            Change::Set { key, value } => {
                self.entries.insert(key.clone(), value.clone());
            }
            Change::Delete { key } => {
                self.entries.remove(key);
            }
        }
    }
}

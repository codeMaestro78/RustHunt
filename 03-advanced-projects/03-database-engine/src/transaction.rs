use crate::history::{History, Revision, load};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Engine {
    stamp: u64,
    history: History,
}

pub struct Transaction {
    stamp: u64,
    changes: BTreeMap<String, Option<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Conflict,
    RevisionExhausted,
}

impl Engine {
    pub fn begin(&self) -> Transaction {
        Transaction {
            stamp: self.stamp,
            changes: BTreeMap::new(),
        }
    }

    pub fn get<'a>(&'a self, transaction: &'a Transaction, key: &str) -> Option<&'a str> {
        match transaction.changes.get(key) {
            Some(value) => value.as_deref(),
            None => load(&self.history, key, transaction.stamp),
        }
    }

    pub fn commit(&mut self, transaction: Transaction) -> Result<(), Error> {
        for key in transaction.changes.keys() {
            if self
                .history
                .get(key)
                .and_then(|entries| entries.last())
                .is_some_and(|newest| newest.stamp > transaction.stamp && newest.value.is_some())
            {
                return Err(Error::Conflict);
            }
        }
        let stamp = self.stamp.checked_add(1).ok_or(Error::RevisionExhausted)?;
        for (key, value) in transaction.changes {
            self.history
                .entry(key)
                .or_default()
                .push(Revision { stamp, value });
        }
        self.stamp = stamp;
        Ok(())
    }
}

impl Transaction {
    pub fn set(&mut self, key: &str, value: &str) {
        self.changes.insert(key.into(), Some(value.into()));
    }
    pub fn delete(&mut self, key: &str) {
        self.changes.insert(key.into(), None);
    }
}

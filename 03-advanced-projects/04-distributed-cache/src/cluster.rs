use crate::replica::{Cell, Replica};
use std::sync::Arc;

const QUORUM: usize = 2;

#[derive(Default)]
pub struct Cluster {
    nodes: [Replica; 3],
    revision: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NoQuorum,
    UnknownNode,
    RevisionExhausted,
}

impl Cluster {
    pub fn availability(&mut self, index: usize, online: bool) -> Result<(), Error> {
        self.nodes.get_mut(index).ok_or(Error::UnknownNode)?.online = online;
        Ok(())
    }

    pub fn put(&mut self, key: &str, value: &str) -> Result<u64, Error> {
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionExhausted)?;
        self.revision = revision;
        let cell = Cell {
            revision,
            value: Arc::from(value),
        };
        let mut acknowledgments = 0;
        for replica in &mut self.nodes {
            if replica.online {
                replica.records.insert(key.into(), cell.clone());
                acknowledgments += 1;
            }
        }
        if acknowledgments < QUORUM {
            return Err(Error::NoQuorum);
        }
        Ok(revision)
    }

    pub fn get(&self, key: &str) -> Result<Option<&str>, Error> {
        if self.nodes.iter().filter(|replica| replica.online).count() < QUORUM {
            return Err(Error::NoQuorum);
        }
        Ok(self
            .nodes
            .iter()
            .filter(|replica| replica.online)
            .find_map(|replica| replica.records.get(key))
            .map(|record| record.value.as_ref()))
    }

    pub fn replica(&self, index: usize, key: &str) -> Option<(u64, &str)> {
        let cell = self.nodes.get(index)?.records.get(key)?;
        Some((cell.revision, cell.value.as_ref()))
    }
}

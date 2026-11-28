use crate::{Event, ProjectionError};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub balances: HashMap<String, i64>,
    pub checkpoints: HashMap<String, u64>,
}

#[derive(Clone, Default)]
pub struct Projection {
    state: Arc<Mutex<Snapshot>>,
}

impl Projection {
    pub fn snapshot(&self) -> Result<Snapshot, ProjectionError> {
        self.state
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ProjectionError::Poisoned)
    }

    pub fn apply(&self, events: &[Event]) -> Result<(), ProjectionError> {
        let mut state = self.state.lock().map_err(|_| ProjectionError::Poisoned)?;
        for event in events {
            let checkpoint = state
                .checkpoints
                .get(&event.partition)
                .copied()
                .unwrap_or(0);
            if event.sequence < checkpoint {
                continue;
            }
            state
                .checkpoints
                .insert(event.partition.clone(), event.sequence);
            let previous = state.balances.get(&event.account).copied().unwrap_or(0);
            let balance = previous.checked_add(event.delta).ok_or_else(|| {
                ProjectionError::ArithmeticOverflow {
                    account: event.account.clone(),
                }
            })?;
            state.balances.insert(event.account.clone(), balance);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_partitions() {
        let projection = Projection::default();
        projection
            .apply(&[
                Event::new("west", 1, "a", 8),
                Event::new("east", 1, "a", -3),
            ])
            .unwrap();
        let snapshot = projection.snapshot().unwrap();
        assert_eq!(snapshot.balances["a"], 5);
        assert_eq!(snapshot.checkpoints["west"], 1);
        assert_eq!(snapshot.checkpoints["east"], 1);
    }
}

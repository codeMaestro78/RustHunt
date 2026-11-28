use crate::Clock;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub resource: String,
    pub token: u64,
    pub deadline: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseError {
    Busy,
    InvalidDuration,
    DeadlineOverflow,
    Stale,
    Poisoned,
}

struct State {
    active: HashMap<String, Lease>,
    next_token: u64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            active: HashMap::new(),
            next_token: 1,
        }
    }
}

#[derive(Clone)]
pub struct Registry<C: Clock> {
    clock: C,
    state: Arc<Mutex<State>>,
}
impl<C: Clock> Registry<C> {
    pub fn new(clock: C) -> Self {
        Self {
            clock,
            state: Arc::new(Mutex::new(State::default())),
        }
    }
    pub fn acquire(&self, resource: &str, duration: u64) -> Result<Lease, LeaseError> {
        if duration == 0 {
            return Err(LeaseError::InvalidDuration);
        }
        let mut state = self.state.lock().map_err(|_| LeaseError::Poisoned)?;
        let now = self.clock.now();
        if state
            .active
            .get(resource)
            .is_some_and(|lease| lease.deadline >= now)
        {
            return Err(LeaseError::Busy);
        }
        let lease = Lease {
            resource: resource.into(),
            token: state.next_token,
            deadline: now.saturating_add(duration),
        };
        state.next_token += 1;
        state.active.insert(resource.into(), lease.clone());
        Ok(lease)
    }
    pub fn release(&self, lease: &Lease) -> Result<(), LeaseError> {
        let mut state = self.state.lock().map_err(|_| LeaseError::Poisoned)?;
        if state.active.remove(&lease.resource).is_none() {
            return Err(LeaseError::Stale);
        }
        Ok(())
    }
    pub fn current(&self, resource: &str) -> Result<Option<Lease>, LeaseError> {
        let state = self.state.lock().map_err(|_| LeaseError::Poisoned)?;
        Ok(state
            .active
            .get(resource)
            .filter(|lease| lease.deadline > self.clock.now())
            .cloned())
    }
}

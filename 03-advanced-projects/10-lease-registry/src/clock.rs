use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
}

#[derive(Clone, Default)]
pub struct ManualClock(Arc<AtomicU64>);
impl ManualClock {
    pub fn set(&self, now: u64) {
        self.0.store(now, Ordering::SeqCst);
    }
}
impl Clock for ManualClock {
    fn now(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clones_observe_updates() {
        let clock = ManualClock::default();
        let other = clock.clone();
        clock.set(42);
        assert_eq!(other.now(), 42);
    }
}

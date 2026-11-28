use rf_lease_registry::{LeaseError, ManualClock, Registry};

#[test]
fn deadline_boundary() {
    let clock = ManualClock::default();
    let registry = Registry::new(clock.clone());
    registry.acquire("report", 10).unwrap();
    clock.set(10);
    assert!(registry.acquire("report", 5).is_ok());
}

#[test]
fn reacquired_resource() {
    let clock = ManualClock::default();
    let registry = Registry::new(clock.clone());
    let old = registry.acquire("report", 5).unwrap();
    clock.set(6);
    let current = registry.acquire("report", 5).unwrap();
    assert_ne!(old.token, current.token);
    assert_eq!(registry.release(&old), Err(LeaseError::Stale));
    assert_eq!(registry.current("report").unwrap(), Some(current));
}

#[test]
fn overflowing_deadline() {
    let clock = ManualClock::default();
    clock.set(u64::MAX - 1);
    let registry = Registry::new(clock);
    assert_eq!(
        registry.acquire("report", 2),
        Err(LeaseError::DeadlineOverflow)
    );
    assert_eq!(registry.current("report").unwrap(), None);
}

#[test]
fn separate_resources_and_zero_duration() {
    let registry = Registry::new(ManualClock::default());
    let a = registry.acquire("a", 10).unwrap();
    let b = registry.acquire("b", 10).unwrap();
    assert_ne!(a.token, b.token);
    assert_eq!(registry.acquire("a", 1), Err(LeaseError::Busy));
    assert_eq!(registry.acquire("c", 0), Err(LeaseError::InvalidDuration));
    registry.release(&a).unwrap();
    assert_eq!(registry.current("a").unwrap(), None);
}

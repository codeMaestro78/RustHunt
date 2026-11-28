use rf_rate_limiting_service::Limiter;
use std::{sync::Barrier, thread};

fn limiter() -> Limiter {
    Limiter::new(1.try_into().unwrap(), 10.try_into().unwrap())
}

#[test]
fn simultaneous_preflights() {
    let limiter = limiter();
    let barrier = Barrier::new(2);
    let admitted = thread::scope(|scope| {
        let attempt = || {
            let pending = limiter.prepare("report", 6);
            barrier.wait();
            pending.finish()
        };
        let first = scope.spawn(attempt);
        let second = scope.spawn(attempt);
        usize::from(first.join().unwrap()) + usize::from(second.join().unwrap())
    });
    assert_eq!(admitted, 1);
}

#[test]
fn request_at_rollover() {
    let limiter = limiter();
    assert!(limiter.admit("viewer", 6));
    assert!(!limiter.admit("viewer", 15));
    assert!(limiter.admit("viewer", 16));
}

#[test]
fn unrelated_clients_and_dropped_preflight() {
    let limiter = limiter();
    let _unused = limiter.prepare("editor", 2);
    assert!(limiter.admit("editor", 2));
    assert!(limiter.admit("reader", 2));
    assert!(!limiter.admit("editor", 2));
}

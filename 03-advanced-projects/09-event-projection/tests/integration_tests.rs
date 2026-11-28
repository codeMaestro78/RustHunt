use rf_event_projection::{Event, Projection, ProjectionError};
use std::thread;

#[test]
fn replayed_delivery() {
    let projection = Projection::default();
    let event = Event::new("orders", 1, "stock", 7);
    projection.apply(std::slice::from_ref(&event)).unwrap();
    projection.apply(&[event]).unwrap();
    assert_eq!(projection.snapshot().unwrap().balances["stock"], 7);
}

#[test]
fn interrupted_batch() {
    let projection = Projection::default();
    projection
        .apply(&[Event::new("orders", 1, "stock", i64::MAX)])
        .unwrap();
    let before = projection.snapshot().unwrap();
    let result = projection.apply(&[
        Event::new("orders", 2, "other", 4),
        Event::new("orders", 3, "stock", 1),
    ]);
    assert!(matches!(
        result,
        Err(ProjectionError::ArithmeticOverflow { .. })
    ));
    assert_eq!(projection.snapshot().unwrap(), before);
}

#[test]
fn out_of_order_delivery() {
    let projection = Projection::default();
    let result = projection.apply(&[Event::new("orders", 3, "stock", 5)]);
    assert_eq!(
        result,
        Err(ProjectionError::SequenceGap {
            partition: "orders".into(),
            expected: 1,
            actual: 3
        })
    );
    assert_eq!(projection.snapshot().unwrap(), Default::default());
}

#[test]
fn concurrent_partitions() {
    let projection = Projection::default();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let projection = projection.clone();
            thread::spawn(move || {
                projection
                    .apply(&[Event::new(&format!("p{i}"), 1, "total", 1)])
                    .unwrap()
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let snapshot = projection.snapshot().unwrap();
    assert_eq!(snapshot.balances["total"], 8);
    assert_eq!(snapshot.checkpoints.len(), 8);
}

use rf_ownership_bugs::{Envelope, deliver};
use std::sync::mpsc;

#[test]
fn handoff_identity() {
    let (sender, receiver) = mpsc::channel();
    let payload = vec![3, 8, 9, 1];
    let address = payload.as_ptr();
    let receipt = deliver(&sender, Envelope { id: 31, payload }).unwrap();
    let received = receiver.try_recv().unwrap();
    assert_eq!((receipt.id, receipt.bytes), (31, 4));
    assert_eq!(received.payload, [3, 8, 9, 1]);
    assert_eq!(received.payload.as_ptr(), address);
}

#[test]
fn receiver_unavailable() {
    let (sender, receiver) = mpsc::channel();
    drop(receiver);
    let returned = deliver(
        &sender,
        Envelope {
            id: 9,
            payload: vec![20],
        },
    )
    .err()
    .unwrap()
    .0;
    assert_eq!(returned.id, 9);
    assert_eq!(returned.payload, [20]);
}

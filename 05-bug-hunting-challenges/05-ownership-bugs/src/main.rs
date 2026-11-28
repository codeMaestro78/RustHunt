use rf_ownership_bugs::{Envelope, deliver};
use std::sync::mpsc;

fn main() {
    let (sender, receiver) = mpsc::channel();
    let receipt = deliver(
        &sender,
        Envelope {
            id: 14,
            payload: vec![3, 9, 2],
        },
    )
    .unwrap();
    println!("Delivered {} bytes for {}", receipt.bytes, receipt.id);
    println!("Queued: {:?}", receiver.recv().unwrap().payload);
}

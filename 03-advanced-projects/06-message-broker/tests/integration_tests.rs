use rf_message_broker::{Broker, Report};
use std::{
    sync::{Arc, Barrier, mpsc::TryRecvError},
    thread,
};

#[test]
fn two_topic_observers() {
    let broker = Arc::new(Broker::default());
    let first = broker.subscribe("build", 2.try_into().unwrap());
    let second = broker.subscribe("build", 2.try_into().unwrap());

    let start = Barrier::new(3);
    thread::scope(|scope| {
        for message in ["compile", "test"] {
            let broker = Arc::clone(&broker);
            let start = &start;
            scope.spawn(move || {
                start.wait();
                assert_eq!(broker.publish("build", message).delivered, 2);
            });
        }
        start.wait();
    });
    let first: Vec<_> = first.try_iter().collect();
    let second: Vec<_> = second.try_iter().collect();
    assert_eq!(first.len(), 2);
    assert_eq!(first, second);
}

#[test]
fn subscriber_recovers_after_burst() {
    let broker = Broker::default();
    let receiver = broker.subscribe("alerts", 1.try_into().unwrap());
    assert_eq!(broker.publish("alerts", "first").delivered, 1);
    assert_eq!(broker.publish("alerts", "second").backpressured, 1);
    assert_eq!(&*receiver.try_recv().unwrap(), "first");
    assert_eq!(broker.publish("alerts", "third").delivered, 1);
    assert_eq!(&*receiver.try_recv().unwrap(), "third");
}

#[test]
fn separate_topic() {
    let broker = Broker::default();
    let receiver = broker.subscribe("archive", 1.try_into().unwrap());
    assert_eq!(broker.publish("build", "compiled"), Report::default());
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
}

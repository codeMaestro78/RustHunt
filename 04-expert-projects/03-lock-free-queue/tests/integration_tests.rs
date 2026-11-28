use rf_lock_free_queue::channel;
use std::{sync::Barrier, thread};

#[test]
fn producer_budget() {
    let (mut writer, mut reader) = channel(2.try_into().unwrap()).unwrap();
    assert_eq!(writer.try_push(10), Ok(()));
    assert_eq!(writer.try_push(11), Ok(()));
    assert_eq!(writer.try_push(12), Err(12));
    assert!(reader.try_pop().is_some());
    assert_eq!(writer.try_push(12), Ok(()));
}

#[test]
fn trace_across_threads() {
    let (mut writer, mut reader) = channel(4.try_into().unwrap()).unwrap();
    let staged = Barrier::new(2);
    let (mut writer, accepted, observed) = thread::scope(|scope| {
        let stage = &staged;
        let producer = scope.spawn(move || {
            let results = [7, 92, 33].map(|message| writer.try_push(message));
            stage.wait();
            (writer, results)
        });
        staged.wait();
        let observed = [reader.try_pop(), reader.try_pop(), reader.try_pop()];
        let (writer, accepted) = producer.join().unwrap();
        (writer, accepted, observed)
    });
    assert_eq!(accepted, [Ok(()), Ok(()), Ok(())]);
    assert_eq!(observed, [Some(7), Some(92), Some(33)]);
    for value in [100, 200, 300, 400, 500] {
        assert_eq!(writer.try_push(value), Ok(()));
        assert_eq!(reader.try_pop(), Some(value));
    }
}

#[test]
fn empty_and_unrepresentable_capacity() {
    let (_writer, mut reader) = channel(1.try_into().unwrap()).unwrap();
    assert_eq!(reader.try_pop(), None);
    assert!(channel(usize::MAX.try_into().unwrap()).is_none());
}

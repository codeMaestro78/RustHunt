use rf_mini_runtime::Executor;
use std::{future::poll_fn, task::Poll};

#[allow(
    clippy::waker_clone_wake,
    reason = "Exercise the owned wake path independently."
)]
fn main() {
    let mut polls = 0;
    let mut executor = Executor::default();
    executor.spawn(poll_fn(move |context| {
        polls += 1;
        if polls == 1 {
            context.waker().clone().wake();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }));
    for tick in 1..=3 {
        println!("Tick {tick}: {} pending", executor.tick());
    }
}

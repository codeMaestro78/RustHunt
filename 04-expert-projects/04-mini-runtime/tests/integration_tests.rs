use rf_mini_runtime::Executor;
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};

#[test]
#[allow(
    clippy::waker_clone_wake,
    reason = "Exercise the owned wake path independently."
)]
fn cooperative_yield() {
    let mut executor = Executor::default();
    let mut first = true;
    executor.spawn(poll_fn(move |context| {
        if first {
            first = false;
            context.waker().clone().wake();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }));
    assert_eq!(executor.tick(), 1);
    assert_eq!(executor.tick(), 0);
}

#[test]
fn externally_signaled_input() {
    let mut executor = Executor::default();
    let wake_slot = Rc::new(RefCell::new(None::<Waker>));
    let polls = Rc::new(Cell::new(0));
    let task_slot = Rc::clone(&wake_slot);
    let task_polls = Rc::clone(&polls);
    executor.spawn(poll_fn(move |context| {
        task_polls.set(task_polls.get() + 1);
        if task_polls.get() == 2 {
            return Poll::Ready(());
        }
        *task_slot.borrow_mut() = Some(context.waker().clone());
        Poll::Pending
    }));
    assert_eq!(executor.tick(), 1);
    assert_eq!(executor.tick(), 1);
    assert_eq!(polls.get(), 1);
    wake_slot.borrow().as_ref().unwrap().wake_by_ref();
    assert_eq!(executor.tick(), 0);
    assert_eq!(polls.get(), 2);
}

#[test]
fn completed_jobs_are_retired() {
    let mut executor = Executor::default();
    let visits = Rc::new(Cell::new(0));
    let count = Rc::clone(&visits);
    executor.spawn(async move { count.set(count.get() + 1) });
    assert_eq!(executor.tick(), 0);
    assert_eq!(executor.tick(), 0);
    assert_eq!(visits.get(), 1);
}

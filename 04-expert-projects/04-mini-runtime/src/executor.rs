use crate::signal::Signal;
use std::{
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context, Waker},
};

struct Task {
    job: Pin<Box<dyn Future<Output = ()>>>,
    signal: Arc<Signal>,
}

#[derive(Default)]
pub struct Executor {
    tasks: Vec<Task>,
}

impl Executor {
    pub fn spawn(&mut self, job: impl Future<Output = ()> + 'static) {
        self.tasks.push(Task {
            job: Box::pin(job),
            signal: Arc::new(Signal::ready()),
        });
    }

    /// Poll each task ready for this tick and return the number of tasks still pending.
    pub fn tick(&mut self) -> usize {
        self.tasks.retain_mut(|task| {
            if !task.signal.is_ready() {
                return true;
            }
            let waker = Waker::from(Arc::clone(&task.signal));
            let progress = task.job.as_mut().poll(&mut Context::from_waker(&waker));
            task.signal.clear();
            progress.is_pending()
        });
        self.tasks.len()
    }
}

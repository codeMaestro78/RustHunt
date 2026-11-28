use crate::Worker;
use std::num::NonZeroUsize;
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job(pub u32);

#[derive(Debug, PartialEq, Eq)]
pub enum SubmitError {
    Full(Job),
    Closed(Job),
}

pub(crate) struct Work {
    pub(crate) job: Job,
    pub(crate) reply: oneshot::Sender<u64>,
}

#[derive(Clone)]
pub struct Client(mpsc::Sender<Work>);

pub fn channel(capacity: NonZeroUsize) -> (Client, Worker) {
    let (sender, receiver) = mpsc::channel(capacity.get());
    (Client(sender), Worker::new(receiver))
}

impl Client {
    pub fn try_submit(&self, job: Job) -> Result<oneshot::Receiver<u64>, SubmitError> {
        let (reply, awaiting) = oneshot::channel();
        self.0
            .try_send(Work { job, reply })
            .map_err(|error| SubmitError::Closed(error.into_inner().job))?;
        Ok(awaiting)
    }

    pub async fn submit(&self, job: Job) -> Result<oneshot::Receiver<u64>, SubmitError> {
        let (reply, awaiting) = oneshot::channel();
        self.0
            .send(Work { job, reply })
            .await
            .map_err(|error| SubmitError::Closed(error.0.job))?;
        Ok(awaiting)
    }
}

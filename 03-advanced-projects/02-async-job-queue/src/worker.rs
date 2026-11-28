use crate::queue::{Job, Work};
use tokio::sync::mpsc;

pub struct Worker(mpsc::Receiver<Work>);

impl Worker {
    pub(crate) fn new(receiver: mpsc::Receiver<Work>) -> Self {
        Self(receiver)
    }

    pub async fn run(mut self) -> usize {
        let mut processed = 0;
        while let Some(work) = self.0.recv().await {
            processed += 1;
            if work.reply.send(calculate(work.job)).is_err() {
                break;
            }
        }
        processed
    }
}

fn calculate(job: Job) -> u64 {
    let number = u64::from(job.0);
    number * number
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_input() {
        let value = u64::from(u32::MAX);
        assert_eq!(calculate(Job(u32::MAX)), value * value);
    }
}

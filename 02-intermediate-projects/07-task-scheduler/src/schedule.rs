use crate::ready::{HeapEntry, order};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Job {
    pub label: String,
    pub deadline: u64,
    pub priority: u8,
}

#[derive(Default)]
pub struct Scheduler {
    pending: BinaryHeap<HeapEntry>,
    active: HashMap<u64, Job>,
    sequence: u64,
}

impl Scheduler {
    pub fn schedule(&mut self, job: Job) -> u64 {
        let id = self.sequence;
        self.sequence = self.sequence.checked_add(1).expect("job IDs exhausted");
        self.pending.push(order(job.deadline, job.priority, id));
        self.active.insert(id, job);
        id
    }

    pub fn cancel(&mut self, id: u64) -> bool {
        self.active.remove(&id).is_some()
    }

    pub fn take_ready(&mut self, now: u64) -> Option<Job> {
        let Reverse((deadline, _, id)) = *self.pending.peek()?;
        if deadline > now {
            return None;
        }
        self.pending.pop();
        self.active.remove(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn future_job_stays_pending() {
        let mut scheduler = Scheduler::default();
        scheduler.schedule(Job {
            label: "scan".into(),
            deadline: 20,
            priority: 1,
        });
        assert_eq!(scheduler.take_ready(19), None);
        assert_eq!(scheduler.take_ready(20).unwrap().label, "scan");
    }
}

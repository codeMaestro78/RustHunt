use crate::ring::Ring;
use std::{
    num::NonZeroUsize,
    sync::{Arc, atomic::Ordering},
};

pub struct Producer(Arc<Ring>);
pub struct Consumer(Arc<Ring>);

pub fn channel(capacity: NonZeroUsize) -> Option<(Producer, Consumer)> {
    let ring = Arc::new(Ring::new(capacity.get().checked_add(1)?));
    Some((Producer(Arc::clone(&ring)), Consumer(ring)))
}

impl Producer {
    pub fn try_push(&mut self, value: u64) -> Result<(), u64> {
        let tail = self.0.write.0.load(Ordering::Relaxed);
        let next = self.0.advance(tail);
        if self.0.advance(next) == self.0.read.0.load(Ordering::Acquire) {
            return Err(value);
        }
        self.0.slots[tail].store(value, Ordering::Relaxed);
        self.0.write.0.store(next, Ordering::Release);
        Ok(())
    }
}

impl Consumer {
    pub fn try_pop(&mut self) -> Option<u64> {
        let head = self.0.read.0.load(Ordering::Relaxed);
        if head == self.0.write.0.load(Ordering::Acquire) {
            return None;
        }
        let next = self.0.advance(head);
        let value = self.0.slots[next].load(Ordering::Relaxed);
        self.0.read.0.store(next, Ordering::Release);
        Some(value)
    }
}

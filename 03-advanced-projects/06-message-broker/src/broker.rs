use crate::delivery::{Report, fanout};
use std::{
    collections::HashMap,
    num::NonZeroUsize,
    sync::{Arc, Mutex, mpsc},
};

#[derive(Default)]
pub struct Broker {
    topics: Mutex<HashMap<String, Vec<mpsc::SyncSender<Arc<str>>>>>,
}

impl Broker {
    pub fn subscribe(&self, topic: &str, capacity: NonZeroUsize) -> mpsc::Receiver<Arc<str>> {
        let (sender, receiver) = mpsc::sync_channel(capacity.get());
        self.topics
            .lock()
            .unwrap()
            .entry(topic.into())
            .or_default()
            .push(sender);
        receiver
    }

    pub fn publish(&self, topic: &str, message: &str) -> Report {
        let mut topics = self.topics.lock().unwrap();
        let Some(subscribers) = topics.get_mut(topic) else {
            return Report::default();
        };
        let report = fanout(subscribers, &Arc::from(message));
        if subscribers.is_empty() {
            topics.remove(topic);
        }
        report
    }
}

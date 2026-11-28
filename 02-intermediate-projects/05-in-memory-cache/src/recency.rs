use std::collections::VecDeque;

pub(crate) struct Recency<K>(VecDeque<K>);

impl<K: Eq + Clone> Recency<K> {
    pub(crate) fn new() -> Self {
        Self(VecDeque::new())
    }

    pub(crate) fn touch(&mut self, key: &K) {
        self.remove(key);
        self.0.push_back(key.clone());
    }

    pub(crate) fn remove(&mut self, key: &K) {
        self.0.retain(|entry| entry != key);
    }

    pub(crate) fn oldest(&mut self) -> Option<K> {
        self.0.pop_front()
    }
}

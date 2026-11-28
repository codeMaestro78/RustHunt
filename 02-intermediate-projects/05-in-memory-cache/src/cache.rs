use crate::recency::Recency;
use std::{collections::HashMap, hash::Hash};

struct Entry<V> {
    expires: u64,
    value: V,
}

pub struct Cache<K, V> {
    capacity: usize,
    entries: HashMap<K, Entry<V>>,
    recency: Recency<K>,
}

impl<K: Eq + Hash + Clone, V> Cache<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: HashMap::new(),
            recency: Recency::new(),
        }
    }

    pub fn insert(&mut self, key: K, value: V, expires: u64, now: u64) {
        if self.capacity == 0 || expires <= now {
            return;
        }
        self.entries.retain(|old_key, entry| {
            if entry.expires <= now {
                self.recency.remove(old_key);
                false
            } else {
                true
            }
        });
        if self.entries.len() == self.capacity && !self.entries.contains_key(&key) {
            let oldest = self
                .recency
                .oldest()
                .expect("a full cache has an eviction candidate");
            self.entries.remove(&oldest);
        }
        self.recency.touch(&key);
        self.entries.insert(key, Entry { expires, value });
    }

    pub fn get(&mut self, key: &K, now: u64) -> Option<&V> {
        if self
            .entries
            .get(key)
            .is_some_and(|entry| entry.expires < now)
        {
            self.entries.remove(key);
            self.recency.remove(key);
        }
        self.entries.get(key).map(|entry| &entry.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_value() {
        let mut cache = Cache::new(1);
        cache.insert("build", 7, 10, 0);
        cache.insert("build", 8, 12, 2);
        assert_eq!(cache.get(&"build", 11), Some(&8));
    }
}

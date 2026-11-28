use crate::slot::{Handle, Slot};

pub struct Pool<T> {
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
}

impl<T> Pool<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            slots: std::iter::repeat_with(Slot::new).take(capacity).collect(),
            free: (0..capacity).rev().collect(),
        }
    }

    pub fn insert(&mut self, value: T) -> Option<Handle> {
        let index = *self.free.first()?;
        self.free.pop();
        let slot = &mut self.slots[index];
        slot.value = Some(value);
        Some(Handle {
            index,
            generation: slot.generation,
        })
    }

    pub fn get(&self, handle: Handle) -> Option<&T> {
        self.slots.get(handle.index)?.value.as_ref()
    }

    pub fn remove(&mut self, handle: Handle) -> Option<T> {
        let slot = self.slots.get_mut(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        let value = slot.value.take()?;
        if slot.next_generation() {
            self.free.push(handle.index);
        }
        Some(value)
    }
}

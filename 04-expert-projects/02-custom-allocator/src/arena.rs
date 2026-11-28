use crate::free::Free;
use std::{alloc::Layout, collections::HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allocation {
    pub offset: usize,
    size: usize,
    serial: u64,
}

#[repr(C, align(64))]
struct Storage<const SIZE: usize>([u8; SIZE]);

pub struct Arena<const SIZE: usize> {
    storage: Box<Storage<SIZE>>,
    allocated: HashMap<u64, Allocation>,
    free: Free,
    serial: u64,
}

impl<const SIZE: usize> Default for Arena<SIZE> {
    fn default() -> Self {
        Self {
            storage: Box::new(Storage([0; SIZE])),
            allocated: HashMap::new(),
            free: Free::new(SIZE),
            serial: 0,
        }
    }
}

impl<const SIZE: usize> Arena<SIZE> {
    pub fn allocate(&mut self, layout: Layout) -> Option<Allocation> {
        if layout.size() == 0 || layout.align() > 64 {
            return None;
        }
        let serial = self.serial.checked_add(1)?;
        let offset = self.free.take(layout)?;
        let allocation = Allocation {
            offset,
            size: layout.size(),
            serial,
        };
        self.allocated.insert(serial, allocation);
        self.serial = serial;
        Some(allocation)
    }

    pub fn release(&mut self, allocation: Allocation) -> bool {
        if self.allocated.get(&allocation.serial) != Some(&allocation) {
            return false;
        }
        self.allocated.remove(&allocation.serial);
        self.free
            .give_back(allocation.offset, allocation.offset + allocation.size);
        true
    }

    pub fn bytes(&mut self, allocation: Allocation) -> Option<&mut [u8]> {
        if self.allocated.get(&allocation.serial) != Some(&allocation) {
            return None;
        }
        Some(&mut self.storage.0[allocation.offset..allocation.offset + allocation.size])
    }
}

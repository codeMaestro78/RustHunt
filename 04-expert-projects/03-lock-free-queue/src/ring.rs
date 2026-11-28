use std::sync::atomic::{AtomicU64, AtomicUsize};

#[repr(align(64))]
pub(crate) struct Cursor(pub(crate) AtomicUsize);

pub(crate) struct Ring {
    pub slots: Box<[AtomicU64]>,
    pub read: Cursor,
    pub write: Cursor,
}

impl Ring {
    pub(crate) fn new(size: usize) -> Self {
        let slots = (0..size).map(|_| AtomicU64::new(0)).collect();
        Self {
            slots,
            read: Cursor(AtomicUsize::new(0)),
            write: Cursor(AtomicUsize::new(0)),
        }
    }

    pub(crate) fn advance(&self, index: usize) -> usize {
        if index + 1 == self.slots.len() {
            0
        } else {
            index + 1
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cursor_wraps_at_end() {
        let ring = super::Ring::new(3);
        assert_eq!(ring.advance(0), 1);
        assert_eq!(ring.advance(2), 0);
    }
}

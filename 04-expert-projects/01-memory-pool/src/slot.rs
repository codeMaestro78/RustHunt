#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub(crate) index: usize,
    pub(crate) generation: u64,
}

pub(crate) struct Slot<T> {
    pub(crate) generation: u64,
    pub(crate) value: Option<T>,
}

impl<T> Slot<T> {
    pub(crate) fn new() -> Self {
        Self {
            generation: 0,
            value: None,
        }
    }

    pub(crate) fn next_generation(&mut self) -> bool {
        if let Some(next) = self.generation.checked_add(1) {
            self.generation = next;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_never_wraps() {
        let mut slot = Slot::<()>::new();
        slot.generation = u64::MAX - 1;
        assert!(slot.next_generation());
        assert!(!slot.next_generation());
        assert_eq!(slot.generation, u64::MAX);
    }
}

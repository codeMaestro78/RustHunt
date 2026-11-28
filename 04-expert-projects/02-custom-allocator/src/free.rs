use std::{alloc::Layout, collections::BTreeMap};

#[derive(Default)]
pub(crate) struct Free(BTreeMap<usize, usize>);

impl Free {
    pub(crate) fn new(capacity: usize) -> Self {
        let mut free = Self::default();
        free.give_back(0, capacity);
        free
    }

    pub(crate) fn take(&mut self, layout: Layout) -> Option<usize> {
        let (span_start, span_end, start, end) =
            self.0.iter().find_map(|(&span_start, &span_end)| {
                let start = span_start;
                let end = start.checked_add(layout.size())?;
                (end <= span_end).then_some((span_start, span_end, start, end))
            })?;
        self.0.remove(&span_start);
        self.give_back(span_start, start);
        self.give_back(end, span_end);
        Some(start)
    }

    pub(crate) fn give_back(&mut self, start: usize, end: usize) {
        if start < end {
            self.0.insert(start, end);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustion_and_split() {
        let mut free = Free::new(8);
        assert_eq!(free.take(Layout::from_size_align(7, 1).unwrap()), Some(0));
        assert_eq!(free.take(Layout::from_size_align(2, 1).unwrap()), None);
        assert_eq!(free.take(Layout::from_size_align(1, 1).unwrap()), Some(7));
    }
}

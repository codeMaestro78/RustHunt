use std::cmp::Reverse;

pub(crate) type HeapEntry = Reverse<(u64, u8, u64)>;

pub(crate) fn order(deadline: u64, priority: u8, sequence: u64) -> HeapEntry {
    Reverse((deadline, priority, sequence))
}

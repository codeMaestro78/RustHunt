use rf_custom_allocator::Arena;
use std::alloc::Layout;

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

#[test]
fn mixed_layout_workload() {
    let mut arena = Arena::<32>::default();
    let first = arena.allocate(layout(3, 1)).unwrap();
    arena.bytes(first).unwrap().copy_from_slice(b"one");
    let second = arena.allocate(layout(4, 8)).unwrap();
    assert_eq!(second.offset % 8, 0);
    assert_eq!(arena.bytes(second).unwrap().as_ptr().align_offset(8), 0);
    assert_eq!(arena.bytes(first).unwrap(), b"one");
}

#[test]
fn recycling_page_space() {
    let mut arena = Arena::<12>::default();
    let left = arena.allocate(layout(4, 1)).unwrap();
    let middle = arena.allocate(layout(4, 1)).unwrap();
    arena.allocate(layout(4, 1)).unwrap();
    assert!(arena.release(middle));
    assert!(arena.release(left));
    assert!(arena.allocate(layout(8, 1)).is_some());
}

#[test]
fn lifetime_and_size_bounds() {
    let mut arena = Arena::<16>::default();
    assert!(arena.allocate(layout(0, 1)).is_none());
    assert!(arena.allocate(layout(1, 128)).is_none());
    let first = arena.allocate(layout(8, 1)).unwrap();
    assert!(arena.release(first));
    assert!(!arena.release(first));
    assert!(arena.bytes(first).is_none());
}

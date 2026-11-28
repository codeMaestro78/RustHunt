use rf_custom_allocator::Arena;
use std::alloc::Layout;

fn main() {
    let mut arena = Arena::<32>::default();
    for (size, align) in [(3, 1), (4, 8)] {
        let allocation = arena.allocate(Layout::from_size_align(size, align).unwrap());
        println!("Layout {size}/{align}: {allocation:?}");
    }
}

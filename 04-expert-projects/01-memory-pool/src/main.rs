use rf_memory_pool::Pool;

fn main() {
    let mut pool = Pool::with_capacity(1);
    let old = pool.insert("first frame").unwrap();
    pool.remove(old);
    let new = pool.insert("second frame").unwrap();
    println!(
        "Old handle: {:?}, new handle: {:?}",
        pool.get(old),
        pool.get(new)
    );
}

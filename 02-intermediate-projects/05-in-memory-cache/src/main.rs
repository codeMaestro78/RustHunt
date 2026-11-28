use rf_in_memory_cache::Cache;

fn main() {
    let mut cache = Cache::new(2);
    cache.insert("draft", 10, 20, 0);
    cache.insert("review", 12, 20, 1);
    println!("Read draft: {:?}", cache.get(&"draft", 2));
    cache.insert("publish", 24, 30, 3);
    println!("Read draft after insertion: {:?}", cache.get(&"draft", 3));
}

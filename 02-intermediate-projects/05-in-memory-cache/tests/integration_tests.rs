use rf_in_memory_cache::Cache;

#[test]
fn hot_key_workload() {
    let mut cache = Cache::new(2);
    cache.insert("a", String::from("alpha"), 20, 0);
    cache.insert("b", String::from("beta"), 20, 1);
    assert_eq!(cache.get(&"a", 2).map(String::as_str), Some("alpha"));
    cache.insert("c", String::from("gamma"), 20, 3);
    assert!(cache.get(&"b", 3).is_none());
    assert_eq!(cache.get(&"a", 3).map(String::as_str), Some("alpha"));
}

#[test]
fn delivery_boundary() {
    let mut cache = Cache::new(2);
    cache.insert(7, 9, 10, 1);
    assert_eq!(cache.get(&7, 9), Some(&9));
    assert_eq!(cache.get(&7, 10), None);
}

#[test]
fn empty_capacity_and_expired_slots() {
    let mut empty = Cache::new(0);
    empty.insert(1, 2, 10, 0);
    assert_eq!(empty.get(&1, 1), None);
    let mut cache = Cache::new(2);
    cache.insert("long", 1, 30, 0);
    cache.insert("short", 2, 2, 1);
    cache.insert("new", 3, 35, 3);
    assert_eq!(cache.get(&"long", 3), Some(&1));
    assert_eq!(cache.get(&"short", 3), None);
}

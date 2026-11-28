use rf_memory_pool::Pool;

#[test]
fn active_handles() {
    let mut pool = Pool::with_capacity(2);
    let first = pool.insert(String::from("first")).unwrap();
    let second = pool.insert(String::from("second")).unwrap();
    assert!(pool.insert("excess".into()).is_none());
    assert_ne!(first, second);
    assert_eq!(pool.get(first).map(String::as_str), Some("first"));
    assert_eq!(pool.get(second).map(String::as_str), Some("second"));
}

#[test]
fn slot_reuse() {
    let mut pool = Pool::with_capacity(1);
    let old = pool.insert(13).unwrap();
    assert_eq!(pool.remove(old), Some(13));
    let new = pool.insert(17).unwrap();
    assert_eq!(pool.remove(old), None);
    assert_eq!(pool.get(old), None);
    assert_eq!(pool.get(new), Some(&17));
}

#[test]
fn empty_pool_and_removal() {
    assert!(Pool::with_capacity(0).insert(0).is_none());
    let mut pool = Pool::with_capacity(1);
    let handle = pool.insert(5).unwrap();
    assert_eq!(pool.remove(handle), Some(5));
    assert_eq!(pool.remove(handle), None);
}

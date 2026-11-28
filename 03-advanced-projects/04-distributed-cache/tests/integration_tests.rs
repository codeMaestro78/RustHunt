use rf_distributed_cache::{Cluster, Error};

#[test]
fn restored_replica() {
    let mut cache = Cluster::default();
    assert_eq!(cache.put("index", "v1"), Ok(1));
    cache.availability(0, false).unwrap();
    assert_eq!(cache.put("index", "v2"), Ok(2));
    cache.availability(0, true).unwrap();
    assert_eq!(cache.replica(0, "index"), Some((1, "v1")));
    assert_eq!(cache.get("index"), Ok(Some("v2")));
}

#[test]
fn minority_write_during_partition() {
    let mut cache = Cluster::default();
    cache.put("index", "v1").unwrap();
    cache.availability(1, false).unwrap();
    cache.availability(2, false).unwrap();
    assert_eq!(cache.put("index", "unconfirmed"), Err(Error::NoQuorum));
    assert_eq!(cache.get("index"), Err(Error::NoQuorum));
    assert_eq!(cache.replica(0, "index"), Some((1, "v1")));
}

#[test]
fn clean_cluster() {
    let mut cache = Cluster::default();
    assert_eq!(cache.get("missing"), Ok(None));
    assert_eq!(cache.availability(3, true), Err(Error::UnknownNode));
    let revision = cache.put("index", "initial").unwrap();
    assert_eq!(cache.replica(2, "index"), Some((revision, "initial")));
}

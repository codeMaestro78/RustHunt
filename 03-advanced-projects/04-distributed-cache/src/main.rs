use rf_distributed_cache::Cluster;

fn main() {
    let mut cache = Cluster::default();
    cache.put("index", "v1").unwrap();
    cache.availability(0, false).unwrap();
    cache.put("index", "v2").unwrap();
    cache.availability(0, true).unwrap();
    println!(
        "Resolved {:?}; replicas {:?} and {:?}",
        cache.get("index"),
        cache.replica(0, "index"),
        cache.replica(1, "index")
    );
}

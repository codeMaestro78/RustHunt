use rf_lease_registry::{ManualClock, Registry};
fn main() {
    let registry = Registry::new(ManualClock::default());
    match registry.acquire("worker-1", 10) {
        Ok(lease) => println!("Acquired {} until {}", lease.resource, lease.deadline),
        Err(error) => eprintln!("Lease unavailable: {error:?}"),
    }
}

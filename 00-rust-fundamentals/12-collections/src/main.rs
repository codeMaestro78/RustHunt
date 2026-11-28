use rf_collections::*;

fn main() {
    println!(
        "Counts: {:?}",
        reconcile(&[("bolt", 8), ("washer", 4), ("bolt", 2)])
    );
}

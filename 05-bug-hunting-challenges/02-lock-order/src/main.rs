use rf_lock_order::{Account, Transfer};

fn main() {
    let east = Account::new(4, 20);
    let west = Account::new(7, 10);
    println!(
        "East to west: {:?}",
        Transfer::new(&east, &west, 2).unwrap().lock_plan()
    );
    println!(
        "West to east: {:?}",
        Transfer::new(&west, &east, 2).unwrap().lock_plan()
    );
}

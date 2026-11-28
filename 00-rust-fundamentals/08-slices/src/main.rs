use rf_slices::*;

fn main() {
    println!("Latest samples: {:?}", latest(&[18, 20, 17, 23], 2));
}

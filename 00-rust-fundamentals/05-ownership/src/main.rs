use rf_ownership::*;

fn main() {
    let (label, manifest) = dispatch(String::from("Ada"));
    println!("{label} | {manifest}");
}

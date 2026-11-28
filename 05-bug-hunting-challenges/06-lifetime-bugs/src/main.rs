use rf_lifetime_bugs::lookup;

fn main() {
    let line = String::from("tenant=studio; region=west");
    let key = String::from("region");
    println!("Region: {:?}", lookup(&line, &key));
}

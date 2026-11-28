use rf_simple_database::Database;

fn main() {
    let journal = include_bytes!("../fixtures/deployments.jsonl");
    let database = Database::read(journal.as_slice()).expect("valid deployment journal");
    println!("stable = {:?}", database.get("stable"));
    println!("canary = {:?}", database.get("canary"));
}

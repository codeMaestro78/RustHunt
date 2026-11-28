use rf_password_validator::Policy;

fn main() {
    for demonstration in ["Orchard7", "Orchard٣", "Aé猫🙂7"] {
        println!("{:?}", Policy.review(demonstration));
    }
}

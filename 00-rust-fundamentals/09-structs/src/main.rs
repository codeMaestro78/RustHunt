use rf_structs::*;

fn main() {
    let mut loan = Loan::new(20);
    for _ in 0..3 {
        let renewed = loan.renew();
        println!("Renewed: {renewed}, due day: {}", loan.due_day());
    }
}

use rf_structs::*;

#[test]
fn operational_example() {
    let mut loan = Loan::new(20);
    assert!(loan.renew());
    assert!(loan.renew());
    assert_eq!(loan.due_day(), 34);
    assert!(!loan.renew());
}

#[test]
fn boundary_case() {
    let mut loan = Loan::new(20);
    loan.renew();
    loan.renew();
    loan.renew();
    assert_eq!(loan.due_day(), 34);
}

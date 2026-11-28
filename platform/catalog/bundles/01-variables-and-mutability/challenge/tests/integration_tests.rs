use rf_variables_and_mutability::*;

#[test]
fn operational_example() {
    assert_eq!(final_stock(12, &[5, -3, 2]), 16);
}

#[test]
fn boundary_case() {
    assert_eq!(final_stock(0, &[]), 0);
}

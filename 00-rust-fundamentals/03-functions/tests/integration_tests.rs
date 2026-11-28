use rf_functions::*;

#[test]
fn operational_example() {
    assert_eq!(quote(4500, 3, 500), 13000);
}

#[test]
fn boundary_case() {
    assert_eq!(quote(300, 2, 500), 100);
}

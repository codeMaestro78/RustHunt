use rf_modules::*;

#[test]
fn operational_example() {
    assert_eq!(shipping_receipt(1200), "1200 g | 750 cents");
}

#[test]
fn boundary_case() {
    assert_eq!(shipping_receipt(1000), "1000 g | 450 cents");
}

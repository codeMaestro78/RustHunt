use rf_primitive_data_types::*;

#[test]
fn operational_example() {
    assert_eq!(mean_celsius(&[-3, 0]), Some(-1.5));
}

#[test]
fn boundary_case() {
    assert_eq!(mean_celsius(&[]), None);
}

use rf_slices::*;

#[test]
fn operational_example() {
    assert_eq!(latest(&[18, 20, 17, 23], 2), &[17, 23]);
}

#[test]
fn boundary_case() {
    assert!(latest(&[21], 0).is_empty());
    assert_eq!(latest(&[21], 4), &[21]);
}

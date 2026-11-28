use rf_collections::*;

#[test]
fn operational_example() {
    let totals = reconcile(&[("washer", 4), ("bolt", 8), ("bolt", 2)]);
    assert_eq!(
        totals.into_iter().collect::<Vec<_>>(),
        [("bolt", 10), ("washer", 4)]
    );
}

#[test]
fn boundary_case() {
    assert!(reconcile(&[]).is_empty());
}

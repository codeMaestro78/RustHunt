use rf_ownership::*;

#[test]
fn operational_example() {
    assert_eq!(
        dispatch("Ada".into()),
        ("Ship to: Ada".into(), "Recipient: Ada".into())
    );
}

#[test]
fn boundary_case() {
    assert_eq!(dispatch("Zoë".into()).1, "Recipient: Zoë");
}

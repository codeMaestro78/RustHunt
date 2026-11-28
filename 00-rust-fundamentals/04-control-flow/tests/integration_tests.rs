use rf_control_flow::*;

#[test]
fn operational_example() {
    assert_eq!(route(90, true), "Escalations");
}

#[test]
fn boundary_case() {
    assert_eq!(route(60, false), "Follow-up");
}

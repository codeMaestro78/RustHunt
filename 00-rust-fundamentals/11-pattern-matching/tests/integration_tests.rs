use rf_pattern_matching::*;

#[test]
fn operational_example() {
    assert_eq!(instructions(LockerSize::Large, Some("3951")), "Loading bay");
    assert_eq!(instructions(LockerSize::Small, Some("1848")), "Lobby");
}

#[test]
fn boundary_case() {
    assert_eq!(instructions(LockerSize::Large, None), "Service desk");
}

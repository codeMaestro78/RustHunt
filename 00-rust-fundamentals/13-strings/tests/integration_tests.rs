use rf_strings::*;

#[test]
fn operational_example() {
    let name = include_str!("../fixtures/station.txt").trim_end();
    assert_eq!(preview(name, 2), "京都");
}

#[test]
fn boundary_case() {
    assert_eq!(preview("Å", 0), "");
    assert_eq!(preview("", 8), "");
    assert_eq!(preview("Å", 8), "Å");
}

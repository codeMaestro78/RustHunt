use rf_borrowing::*;

#[test]
fn operational_example() {
    let mut items = vec!["mug".into(), "tea".into()];
    assert_eq!(
        append_item(&mut items, "note".into()).as_deref(),
        Some("mug")
    );
    assert_eq!(items, ["mug", "tea", "note"]);
}

#[test]
fn boundary_case() {
    let mut items = Vec::new();
    assert_eq!(append_item(&mut items, "tape".into()), None);
    assert_eq!(items, ["tape"]);
}

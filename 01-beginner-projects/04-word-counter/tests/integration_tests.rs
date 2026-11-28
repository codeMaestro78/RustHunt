use rf_word_counter::ranked;

#[test]
fn newsletter_report() {
    let rows = ranked(include_str!("../fixtures/newsletter.txt"));
    assert_eq!(rows, [("été".into(), 2), ("atelier".into(), 1)]);
}

#[test]
fn editorial_summary() {
    assert_eq!(
        ranked("tool kiln forge kiln"),
        [("kiln".into(), 2), ("forge".into(), 1), ("tool".into(), 1)]
    );
}

#[test]
fn empty_input() {
    assert!(ranked("   ...").is_empty());
}

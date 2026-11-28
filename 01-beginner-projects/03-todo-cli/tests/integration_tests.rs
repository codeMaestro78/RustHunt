use rf_todo_cli::{ListError, decode, encode};
const ARCHIVE: &str = include_str!("../fixtures/archive.tsv");

#[test]
fn archive_round_trip() {
    let list = decode(ARCHIVE).unwrap();
    assert_eq!(encode(&list), ARCHIVE);
}

#[test]
fn new_record_after_import() {
    let mut list = decode(ARCHIVE).unwrap();
    assert_eq!(list.add("Schedule pickup"), Ok(9));
    assert_eq!(
        list.tasks().iter().map(|task| task.id).collect::<Vec<_>>(),
        [2, 8, 9]
    );
}

#[test]
fn malformed_record() {
    assert!(matches!(
        decode("1\t0\tFirst\n1\t0\tDuplicate"),
        Err(ListError::InvalidSnapshot)
    ));
}

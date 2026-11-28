use rf_simple_database::{Change, Database, Error};
use std::io;

fn set(key: &str, value: &str) -> Change {
    Change::Set {
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn deployment_recovery() {
    let database =
        Database::read(include_bytes!("../fixtures/deployments.jsonl").as_slice()).unwrap();
    assert_eq!(database.get("stable"), Some("v12"));
    assert_eq!(database.get("canary"), None);
}

struct Unavailable;

impl io::Write for Unavailable {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("injected journal write failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn rejected_transaction() {
    let mut database = Database::default();
    let mut journal = Vec::new();
    database
        .commit(&[set("stable", "v11")], &mut journal)
        .unwrap();
    let result = database.commit(
        &[set("stable", "v12"), set("canary", "v13")],
        &mut Unavailable,
    );
    assert!(matches!(result, Err(Error::Io(_))));
    assert_eq!(database.get("stable"), Some("v11"));
    assert_eq!(database.get("canary"), None);
}

#[test]
fn malformed_journal() {
    assert!(matches!(
        Database::read(b"unfinished".as_slice()),
        Err(Error::Format(_))
    ));
}

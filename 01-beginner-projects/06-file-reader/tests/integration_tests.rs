use rf_file_reader::{Error, excerpt, read_file};
use std::io::Cursor;

#[test]
fn requested_excerpt() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/dispatch.txt");
    assert_eq!(read_file(path, 2, 3).unwrap(), ["loaded", "departed"]);
}

#[test]
fn damaged_input() {
    let bytes = [b'x', b'\n', 0xff, b'\n'];
    assert!(matches!(
        excerpt(Cursor::new(bytes), 1, 2),
        Err(Error::Io(_))
    ));
}

#[test]
fn empty_file_and_missing_path() {
    assert!(excerpt("".as_bytes(), 1, 1).unwrap().is_empty());
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/dispatch.txt/absent");
    assert!(matches!(read_file(path, 1, 1), Err(Error::Io(_))));
}

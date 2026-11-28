use rf_memory_bugs::{Error, consume, relocate};

#[test]
fn overlapping_buffer_move() {
    let mut input = *b"123456";
    relocate(&mut input, 0..4, 2).unwrap();
    assert_eq!(&input, b"121234");
    relocate(&mut input, 2..6, 0).unwrap();
    assert_eq!(&input, b"123434");
}

#[test]
fn retained_prefix_state() {
    let mut input = b"abcdef".to_vec();
    consume(&mut input, 3).unwrap();
    assert_eq!(&input, b"def");
    consume(&mut input, 3).unwrap();
    assert!(input.is_empty());
}

#[test]
fn invalid_move_is_non_mutating() {
    let mut input = b"abcd".to_vec();
    assert_eq!(relocate(&mut input, 1..4, 2), Err(Error::OutOfBounds));
    assert_eq!(relocate(&mut input, 4..4, 5), Err(Error::OutOfBounds));
    assert_eq!(consume(&mut input, 5), Err(Error::OutOfBounds));
    assert_eq!(&input, b"abcd");
}

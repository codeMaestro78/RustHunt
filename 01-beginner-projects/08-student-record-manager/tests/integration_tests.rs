use rf_student_record_manager::{Error, Roster};

#[test]
fn transfer_student() {
    let mut roster = Roster::default();
    roster.enroll(7, "Sam").unwrap();
    roster.grade(7, 90).unwrap();
    assert_eq!(roster.enroll(7, "Sal"), Err(Error::DuplicateId));
    let student = roster.student(7).unwrap();
    assert_eq!(student.name, "Sam");
    assert_eq!(student.average(), Some(90.0));
}

#[test]
fn midterm_report() {
    let mut roster = Roster::default();
    roster.enroll(7, "Sam").unwrap();
    for score in [80, 81] {
        roster.grade(7, score).unwrap();
    }
    assert_eq!(roster.student(7).unwrap().average(), Some(80.5));
}

#[test]
fn validation_and_lookup() {
    let mut roster = Roster::default();
    assert_eq!(roster.enroll(1, " "), Err(Error::EmptyName));
    assert_eq!(roster.grade(1, 90), Err(Error::UnknownId));
    roster.enroll(1, "Nora").unwrap();
    assert_eq!(roster.grade(1, 101), Err(Error::InvalidScore));
    assert_eq!(roster.student(1).unwrap().average(), None);
}

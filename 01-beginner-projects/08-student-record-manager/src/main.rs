use rf_student_record_manager::Roster;

fn main() {
    let mut roster = Roster::default();
    roster.enroll(7, "Sam").unwrap();
    for score in [80, 81] {
        roster.grade(7, score).unwrap();
    }
    let student = roster.student(7).unwrap();
    println!("{}: {:?}", student.name, student.average());
}

use rf_compiler_errors::{Check, report};
use std::fmt;

#[test]
fn multiple_rows() {
    let checks = [
        Check {
            name: "lint".into(),
            passed: true,
        },
        Check {
            name: "tests".into(),
            passed: false,
        },
    ];
    let mut output = String::new();
    report(&mut output, &checks).unwrap();
    assert_eq!(output, "PASS lint\nFAIL tests\n");
}

struct Unavailable;

impl fmt::Write for Unavailable {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn alternate_text_sink() {
    assert_eq!(report(&mut Unavailable, &[]), Ok(()));
    let check = Check {
        name: "ready".into(),
        passed: true,
    };
    assert_eq!(report(&mut Unavailable, &[check]), Err(fmt::Error));
}

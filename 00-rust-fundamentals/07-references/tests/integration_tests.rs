use rf_references::*;

#[test]
fn operational_example() {
    assert_eq!(
        subject("  Build failed  \nRetry after inspection"),
        "Build failed"
    );
}

#[test]
fn boundary_case() {
    assert_eq!(subject("\nOther text"), "");
    assert_eq!(subject(""), "");
}

use rf_mini_shell::{Error, execute};

#[test]
fn delimiter_in_literal() {
    assert_eq!(execute(r#"echo "A|B""#, ""), Ok("A|B\n".into()));
}

#[test]
fn report_pipeline() {
    assert_eq!(
        execute(r#"echo "lag detected" | upper"#, "unused\n"),
        Ok("LAG DETECTED\n".into())
    );
}

#[test]
fn builtin_and_bad_syntax() {
    assert_eq!(
        execute("grep ready", "loaded\nready\n"),
        Ok("ready\n".into())
    );
    assert_eq!(execute("echo value |", ""), Err(Error::Syntax));
    assert_eq!(execute("unknown", ""), Err(Error::UnknownCommand));
}

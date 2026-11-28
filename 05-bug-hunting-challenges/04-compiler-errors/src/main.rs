use rf_compiler_errors::{Check, report};

fn main() -> std::fmt::Result {
    let checks = [Check {
        name: "journal format".into(),
        passed: true,
    }];
    let mut output = String::new();
    report(&mut output, &checks)?;
    print!("{output}");
    Ok(())
}

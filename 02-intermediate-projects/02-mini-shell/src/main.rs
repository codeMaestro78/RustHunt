use rf_mini_shell::execute;

fn main() {
    let line = std::env::args()
        .nth(1)
        .unwrap_or_else(|| r#"echo "daily report" | upper"#.into());
    match execute(&line, "") {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("{error:?}");
            std::process::exit(1);
        }
    }
}

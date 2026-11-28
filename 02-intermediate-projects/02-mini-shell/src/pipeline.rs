use crate::lexer::{Error, parse};

pub fn execute(line: &str, stdin: &str) -> Result<String, Error> {
    let mut output = stdin.to_owned();
    for command in parse(line)? {
        output = run(&command, stdin)?;
    }
    Ok(output)
}

fn run(command: &[String], input: &str) -> Result<String, Error> {
    let (name, args) = command.split_first().expect("parsed command is nonempty");
    match (name.as_str(), args) {
        ("echo", words) => Ok(format!("{}\n", words.join(" "))),
        ("upper", []) => Ok(input.to_uppercase()),
        ("count", []) => Ok(format!("{}\n", input.lines().count())),
        ("grep", [needle]) => Ok(input
            .lines()
            .filter(|line| line.contains(needle))
            .map(|line| format!("{line}\n"))
            .collect()),
        ("upper" | "count" | "grep", _) => Err(Error::Arguments),
        _ => Err(Error::UnknownCommand),
    }
}

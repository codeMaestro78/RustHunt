mod catalog;
mod progress;

use catalog::Challenge;
use progress::{Progress, State};
use std::path::Path;
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "\
RustForge
  rustforge list [--level LEVEL]
  rustforge start ID
  rustforge check ID
  rustforge test ID
  rustforge hint ID --level 1|2|3
  rustforge complete ID
  rustforge status
  rustforge next
  rustforge verify [ID]

Use a full challenge ID from list or a unique directory name.
Verify checks the untouched starter baseline for curriculum maintainers.";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("rustforge: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    if matches!(args.as_slice(), [] | ["--help" | "-h" | "help"]) {
        println!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    }

    let root = catalog::workspace()?;
    let catalog = catalog::load(&root)?;
    let find = |id| catalog::find(&catalog, id);
    match args.as_slice() {
        ["list"] => list(catalog.iter()),
        ["list", "--level", level] if catalog::valid_level(level) => {
            list(catalog.iter().filter(|challenge| challenge.level == *level));
        }
        ["list", "--level", level] => return Err(format!("unknown level {level}").into()),
        ["start", id] => start(&root, find(id)?)?,
        ["check" | "test", id] => return cargo_for(find(id)?, args[0]),
        ["hint", id, "--level", level] => {
            let level = level
                .parse::<u8>()
                .ok()
                .filter(|level| (1..=3).contains(level))
                .ok_or("hint level must be 1, 2, or 3")?;
            print!("{}", std::fs::read_to_string(find(id)?.hint(level))?);
        }
        ["complete", id] => {
            let challenge = find(id)?;
            let result = cargo_for(challenge, "test")?;
            if result != ExitCode::SUCCESS {
                return Ok(result);
            }
            Progress::record(&root, &challenge.id, State::Completed)?;
            println!("Completed {}", challenge.id);
        }
        ["status"] => status(&root, &catalog)?,
        ["next"] => next(&root, &catalog)?,
        ["verify"] => verify(catalog.iter())?,
        ["verify", id] => verify([find(id)?])?,
        _ => return Err("invalid arguments. Run rustforge --help for usage.".into()),
    }
    Ok(ExitCode::SUCCESS)
}

fn list<'a>(challenges: impl IntoIterator<Item = &'a Challenge>) {
    let mut found = false;
    for challenge in challenges {
        found = true;
        println!(
            "{}  {}  [{} · {} min]",
            challenge.id, challenge.title, challenge.level, challenge.minutes,
        );
    }
    if !found {
        println!("No challenges in this level yet.");
    }
}

fn start(root: &Path, challenge: &Challenge) -> Result<()> {
    Progress::record(root, &challenge.id, State::InProgress)?;
    list([challenge]);
    for objective in &challenge.objectives {
        println!("- {objective}");
    }
    if !challenge.prerequisites.is_empty() {
        println!("Recommended first — {}", challenge.prerequisites.join(", "));
    }
    let directory = challenge.directory.strip_prefix(root)?.display();
    println!("Read {directory}/README.md and open {directory}/DEBUGGING_JOURNAL.md.");
    Ok(())
}

fn cargo_for(challenge: &Challenge, subcommand: &str) -> Result<ExitCode> {
    let mut command = rustforge_test_runner::cargo(&challenge.manifest());
    command.args([subcommand, "--locked"]);
    if subcommand == "test" {
        command.arg("--no-fail-fast");
    }
    let status = command.status()?;
    Ok(ExitCode::from(
        status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(1),
    ))
}

fn status(root: &Path, catalog: &[Challenge]) -> Result<()> {
    let progress = Progress::load(root)?;
    let mut complete = 0;
    for challenge in catalog {
        let label = match progress.get(&challenge.id) {
            Some(State::Completed) => {
                complete += 1;
                "completed"
            }
            Some(State::InProgress) => "in progress",
            None => "available",
        };
        println!("{label:12} {}", challenge.id);
    }
    println!("{complete}/{} completed", catalog.len());
    Ok(())
}

fn next(root: &Path, catalog: &[Challenge]) -> Result<()> {
    let progress = Progress::load(root)?;
    let ready = |challenge: &&Challenge| {
        progress.get(&challenge.id) != Some(State::Completed)
            && challenge
                .prerequisites
                .iter()
                .all(|id| progress.get(id) == Some(State::Completed))
    };
    let challenge = catalog
        .iter()
        .filter(ready)
        .min_by_key(|challenge| progress.get(&challenge.id) != Some(State::InProgress));
    if let Some(challenge) = challenge {
        list([challenge]);
        println!("Run rustforge start {}", challenge.id);
    } else {
        println!("All challenges completed.");
    }
    Ok(())
}

fn verify<'a>(challenges: impl IntoIterator<Item = &'a Challenge>) -> Result<()> {
    let mut failures = 0;
    for challenge in challenges {
        match rustforge_test_runner::verify(&challenge.manifest(), challenge.baseline()) {
            Ok(()) => println!("{}  starter failure verified", challenge.id),
            Err(error) => {
                failures += 1;
                eprintln!("{}  verification failed\n{error}", challenge.id);
            }
        }
    }
    if failures != 0 {
        return Err(format!("{failures} starter baseline(s) failed verification").into());
    }
    Ok(())
}

#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Read},
    process::ExitCode,
};

use rustforge_web_runner::{
    MAX_REQUEST_BYTES, RunRequest, RunnerConfig, check_runtime, execute_run, worker,
};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--check-runtime" => {
            check_runtime()?;
            println!("Configured Docker runsc runtime is available");
            return Ok(());
        }
        [flag] if flag == "--worker" => {
            let database_url = env::var("RUSTFORGE_DATABASE_URL")?;
            worker::run(RunnerConfig::from_env()?, &database_url)?;
            return Ok(());
        }
        [] => {}
        _ => return Err("usage: rustforge-web-runner [--check-runtime|--worker]".into()),
    }
    let mut input = Vec::new();
    io::stdin()
        .take(MAX_REQUEST_BYTES as u64 + 1)
        .read_to_end(&mut input)?;
    if input.len() > MAX_REQUEST_BYTES {
        return Err("request exceeds the input limit".into());
    }
    let request: RunRequest = serde_json::from_slice(&input)?;
    let response = execute_run(&RunnerConfig::from_env()?, request)?;
    serde_json::to_writer(io::stdout().lock(), &response)?;
    println!();
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("runner unavailable: {error}");
            ExitCode::FAILURE
        }
    }
}

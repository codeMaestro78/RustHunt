#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Read},
    process::ExitCode,
};

use rustforge_web_runner::{
    MAX_REQUEST_BYTES, RunRequest, RunnerConfig, check_host, check_runtime, execute_run,
    recover_host, worker,
};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--check-runtime" => {
            check_runtime()?;
            println!("Configured Docker runsc runtime is available");
            return Ok(());
        }
        [flag] if flag == "--check-host" => {
            check_host(&RunnerConfig::from_env()?)?;
            println!("Runner host inventory checks passed. Execution remains disabled.");
            return Ok(());
        }
        [flag] if flag == "--recover-host" => {
            recover_host(&RunnerConfig::from_env()?)?;
            println!("Runner host recovery checks passed. Execution remains disabled.");
            return Ok(());
        }
        [flag] if flag == "--staging-worker" => {
            let database_url = env::var("RUSTFORGE_DATABASE_URL")?;
            worker::start_staging(RunnerConfig::from_env()?, &database_url)?;
            return Ok(());
        }
        [flag] if flag == "--worker" => {
            let database_url = env::var("RUSTFORGE_DATABASE_URL")?;
            worker::run(RunnerConfig::from_env()?, &database_url)?;
            return Ok(());
        }
        [] => {}
        _ => {
            return Err(
                "usage: rustforge-web-runner [--check-runtime|--check-host|--recover-host|--staging-worker|--worker]".into(),
            );
        }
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

use std::process::ExitCode;

fn main() -> ExitCode {
    let source = match std::env::args_os().nth(1).map(std::fs::read_to_string) {
        Some(Ok(text)) => text,
        Some(Err(error)) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
        None => include_str!("../fixtures/ledger.csv").to_owned(),
    };
    match rf_expense_tracker::summarize(&source) {
        Ok(totals) => {
            for (category, cents) in totals {
                println!("{category}: {cents} cents");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error:?}");
            ExitCode::FAILURE
        }
    }
}

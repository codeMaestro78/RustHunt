use rf_calculator::evaluate;

fn main() -> std::process::ExitCode {
    let expression = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    match evaluate(&expression) {
        Ok(value) => {
            println!("{value}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("calculation failed: {error:?}");
            std::process::ExitCode::FAILURE
        }
    }
}

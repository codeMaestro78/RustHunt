use rf_temperature_converter::{Unit, convert, parse};

fn main() {
    let input = std::env::args().nth(1).unwrap_or_else(|| "68 F".into());
    match parse(&input).and_then(|(value, unit)| convert(value, unit, Unit::Celsius)) {
        Ok(value) => println!("{value:.2} C"),
        Err(error) => {
            eprintln!("{error:?}");
            std::process::exit(1);
        }
    }
}

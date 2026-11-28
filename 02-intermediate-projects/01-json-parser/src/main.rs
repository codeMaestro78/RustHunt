use rf_json_parser::parse;

fn main() {
    let input = std::env::args()
        .nth(1)
        .unwrap_or_else(|| include_str!("../fixtures/config.json").into());
    match parse(&input) {
        Ok(value) => println!("{value}"),
        Err(error) => {
            eprintln!("{error:?}");
            std::process::exit(1);
        }
    }
}

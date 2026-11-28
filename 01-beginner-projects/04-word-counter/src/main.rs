use rf_word_counter::ranked;

fn main() {
    let text = match std::env::args_os().nth(1) {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        },
        None => include_str!("../fixtures/newsletter.txt").to_owned(),
    };
    for (word, count) in ranked(&text) {
        println!("{count}\t{word}");
    }
}

use rf_url_shortener::Shortener;

fn main() {
    let mut shortener = Shortener::new(5.try_into().unwrap());
    for tick in [0, 1] {
        let code = shortener
            .shorten("https://docs.example/report", tick)
            .unwrap();
        println!("{code} -> {:?}", shortener.resolve(&code, tick));
    }
}

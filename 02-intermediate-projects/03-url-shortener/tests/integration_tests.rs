use rf_url_shortener::{Error, Shortener};

#[test]
fn shared_report_link() {
    let mut links = Shortener::new(5.try_into().unwrap());
    let url = "https://docs.example/report";
    let first = links.shorten(url, 10).unwrap();
    assert_eq!(links.shorten(url, 13), Ok(first.clone()));
    assert_eq!(links.resolve(&first, 14), Some(url));
}

#[test]
fn scheduled_link_retirement() {
    let mut links = Shortener::new(5.try_into().unwrap());
    let url = "https://docs.example/old";
    let code = links.shorten(url, 1).unwrap();
    assert_eq!(links.resolve(&code, 5), Some(url));
    assert_eq!(links.resolve(&code, 6), None);
    assert_ne!(links.shorten(url, 6).unwrap(), code);
}

#[test]
fn invalid_and_distinct_destinations() {
    let mut links = Shortener::new(1.try_into().unwrap());
    assert_eq!(links.shorten("https:///path", 0), Err(Error::InvalidUrl));
    assert_eq!(
        links.shorten("https://docs.example/path", u64::MAX),
        Err(Error::ClockOverflow)
    );
    let a = links.shorten("https://a.example/", 0).unwrap();
    let b = links.shorten("https://b.example/", 0).unwrap();
    assert_ne!(a, b);
}

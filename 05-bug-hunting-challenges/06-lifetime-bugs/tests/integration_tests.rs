use rf_lifetime_bugs::lookup;

#[test]
fn request_key_has_shorter_scope() {
    let line = String::from("tenant=studio; region=west");
    let reply = {
        let filter = String::from("region");
        lookup(&line, &filter)
    };
    assert_eq!(reply, Some("west"));
}

#[test]
fn missing_and_duplicate_fields() {
    assert_eq!(
        lookup("tenant=first; broken; tenant=other", "tenant"),
        Some("first")
    );
    assert_eq!(lookup("tenant=first", "region"), None);
    assert_eq!(lookup("region=", "region"), Some(""));
}

use rf_password_validator::{Issue, Policy};

#[test]
fn international_candidate() {
    assert_eq!(Policy.review("Aé猫🙂7"), [Issue::TooShort]);
}

#[test]
fn numeric_policy() {
    assert_eq!(Policy.review("Orchard٣"), [Issue::MissingDigit]);
}

#[test]
fn accepted_examples() {
    assert!(Policy.review("Orchard7").is_empty());
    assert_eq!(Policy.review("  pass12"), [Issue::Whitespace]);
}

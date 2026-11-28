use crate::{Issue, Policy};

impl Policy {
    pub fn review(&self, candidate: &str) -> Vec<Issue> {
        let mut issues = Vec::new();
        if candidate.len() < 8 {
            issues.push(Issue::TooShort);
        }
        if !candidate.chars().any(|ch| ch.is_ascii_alphabetic()) {
            issues.push(Issue::MissingLetter);
        }
        if !candidate.chars().any(char::is_numeric) {
            issues.push(Issue::MissingDigit);
        }
        if candidate.chars().any(char::is_whitespace) {
            issues.push(Issue::Whitespace);
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_all_missing_requirements() {
        assert_eq!(
            Policy.review(" "),
            [
                Issue::TooShort,
                Issue::MissingLetter,
                Issue::MissingDigit,
                Issue::Whitespace
            ]
        );
    }
}

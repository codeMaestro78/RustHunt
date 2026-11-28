pub struct Check {
    pub name: String,
    pub passed: bool,
}

impl Check {
    pub fn status(&self) -> &'static str {
        if self.passed { "PASS" } else { "FAIL" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels() {
        let check = Check {
            name: "format".into(),
            passed: false,
        };
        assert_eq!(check.status(), "FAIL");
    }
}

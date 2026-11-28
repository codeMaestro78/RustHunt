pub fn route(elapsed_minutes: u32, blocked: bool) -> &'static str {
    if elapsed_minutes > 60 {
        "Follow-up"
    } else if blocked {
        "Escalations"
    } else {
        "Intake"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(route(12, false), "Intake");
    }
}

pub fn subject(message: &str) -> &str {
    let first_line = message.lines().next().unwrap_or_default().to_owned();
    first_line.trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(subject("Network unstable"), "Network unstable");
    }
}

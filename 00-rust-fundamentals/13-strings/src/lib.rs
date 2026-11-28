pub fn preview(name: &str, limit: usize) -> &str {
    &name[..limit.min(name.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(preview("Central", 4), "Cent");
    }
}

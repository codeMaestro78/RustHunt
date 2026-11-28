pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_whitespace().filter_map(|part| {
        let word = part
            .trim_matches(|ch: char| !ch.is_alphabetic())
            .to_ascii_lowercase();
        (!word.is_empty()).then_some(word)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_punctuation_only_fields() {
        assert_eq!(words("! hello... --").collect::<Vec<_>>(), ["hello"]);
    }
}

pub fn append_item(items: &mut Vec<String>, next: String) -> Option<String> {
    let first = items.first();
    items.push(next);
    first.cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        let mut items = vec!["tape".into()];
        assert_eq!(
            append_item(&mut items, "card".into()).as_deref(),
            Some("tape")
        );
    }
}

pub(crate) fn fields(line: &str) -> impl Iterator<Item = (&str, &str)> + '_ {
    line.split(';').filter_map(|field| {
        let (key, value) = field.split_once('=')?;
        let key = key.trim();
        (!key.is_empty()).then_some((key, value.trim()))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn field_parts_are_trimmed() {
        assert_eq!(
            super::fields(" tenant = studio ; broken ").collect::<Vec<_>>(),
            [("tenant", "studio")]
        );
    }
}

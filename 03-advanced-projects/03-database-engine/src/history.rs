use std::collections::BTreeMap;

pub(crate) struct Revision {
    pub stamp: u64,
    pub value: Option<String>,
}

pub(crate) type History = BTreeMap<String, Vec<Revision>>;

pub(crate) fn load<'a>(history: &'a History, key: &str, _snapshot: u64) -> Option<&'a str> {
    history.get(key)?.last()?.value.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_key_has_no_value() {
        assert_eq!(load(&History::new(), "missing", 0), None);
    }
}

use crate::record::fields;

pub fn lookup(line: &str, key: &str) -> Option<&str> {
    fields(line)
        .find(|(field, _)| *field == key)
        .map(|(_, value)| value)
}

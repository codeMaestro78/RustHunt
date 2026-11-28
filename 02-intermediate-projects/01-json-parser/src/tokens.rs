use serde_json::Value;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Syntax,
    TooDeep,
    TrailingInput,
}

pub(crate) fn trim(input: &mut &str) {
    *input = input.trim_start_matches([' ', '\t', '\n', '\r']);
}

pub(crate) fn eat(input: &mut &str, token: char) -> bool {
    trim(input);
    if let Some(rest) = input.strip_prefix(token) {
        *input = rest;
        true
    } else {
        false
    }
}

pub(crate) fn string(input: &mut &str) -> Result<String, Error> {
    trim(input);
    if !input.starts_with('"') {
        return Err(Error::Syntax);
    }
    let mut escaped = false;
    for (offset, byte) in input.bytes().enumerate().skip(1) {
        if byte == b'"' && !escaped {
            let (raw, rest) = input.split_at(offset + 1);
            let decoded = serde_json::from_str(raw).map_err(|_| Error::Syntax)?;
            *input = rest;
            return Ok(decoded);
        }
        escaped = byte == b'\\' && !escaped;
    }
    Err(Error::Syntax)
}

pub(crate) fn scalar(input: &mut &str) -> Result<Value, Error> {
    let end = input
        .find([' ', '\t', '\n', '\r', ',', ']', '}'])
        .unwrap_or(input.len());
    let (raw, rest) = input.split_at(end);
    let value = serde_json::from_str(raw).map_err(|_| Error::Syntax)?;
    *input = rest;
    Ok(value)
}

#[cfg(test)]
mod tests {
    #[test]
    fn escaped_quote() {
        let mut input = r#""say \"hi\"" trailing"#;
        assert_eq!(super::string(&mut input).unwrap(), r#"say "hi""#);
        assert_eq!(input, " trailing");
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Syntax,
    UnknownCommand,
    Arguments,
}

pub(crate) fn parse(line: &str) -> Result<Vec<Vec<String>>, Error> {
    let mut pipeline = vec![Vec::new()];
    let mut word = String::new();
    let mut started = false;
    let mut quote = false;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            word.push(ch);
            started = true;
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quote = !quote;
            started = true;
            continue;
        }
        if ch == '|' || (ch.is_whitespace() && !quote) {
            if started {
                pipeline.last_mut().unwrap().push(std::mem::take(&mut word));
                started = false;
            }
            if ch == '|' {
                pipeline.push(Vec::new());
            }
        } else {
            started = true;
            word.push(ch);
        }
    }
    if quote || escaped {
        return Err(Error::Syntax);
    }
    if started {
        pipeline.last_mut().unwrap().push(word);
    }
    if pipeline.iter().any(Vec::is_empty) {
        return Err(Error::Syntax);
    }
    Ok(pipeline)
}

#[cfg(test)]
mod tests {
    #[test]
    fn preserves_quoted_whitespace() {
        assert_eq!(
            super::parse(r#"echo "a b""#).unwrap(),
            [vec!["echo", "a b"]]
        );
    }
}

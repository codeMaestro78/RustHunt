use crate::tokens::{Error, eat, scalar, string, trim};
use serde_json::{Map, Value};

const MAX_DEPTH: usize = 32;

pub fn parse(mut input: &str) -> Result<Value, Error> {
    let value = value(&mut input, 0)?;
    Ok(value)
}

fn value(input: &mut &str, depth: usize) -> Result<Value, Error> {
    trim(input);
    match input.as_bytes().first() {
        Some(b'{' | b'[') if depth == MAX_DEPTH => Err(Error::TooDeep),
        Some(b'{') => object(input, depth + 1),
        Some(b'[') => array(input, depth + 1),
        Some(b'"') => string(input).map(Value::String),
        Some(b'-' | b'0'..=b'9' | b'n' | b't' | b'f') => scalar(input),
        _ => Err(Error::Syntax),
    }
}

fn array(input: &mut &str, depth: usize) -> Result<Value, Error> {
    eat(input, '[');
    let mut items = Vec::new();
    if !eat(input, ']') {
        loop {
            items.push(value(input, depth)?);
            if eat(input, ']') {
                break;
            }
            if !eat(input, ',') {
                return Err(Error::Syntax);
            }
        }
    }
    Ok(Value::Array(items))
}

fn object(input: &mut &str, depth: usize) -> Result<Value, Error> {
    eat(input, '{');
    let mut items = Map::new();
    if !eat(input, '}') {
        loop {
            let key = string(input)?;
            if !eat(input, ':') {
                return Err(Error::Syntax);
            }
            let decoded = value(input, depth)?;
            items.entry(key).or_insert(decoded);
            if eat(input, '}') {
                break;
            }
            if !eat(input, ',') {
                return Err(Error::Syntax);
            }
        }
    }
    Ok(Value::Object(items))
}

use std::io::{self, BufRead, BufReader, Read};

const HEADER_LIMIT: usize = 8192;
const BODY_LIMIT: usize = 65536;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    BadResponse,
    MissingLength,
    TooLarge,
    Unsupported,
    InvalidTarget,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

pub fn decode(source: impl Read) -> Result<Response, Error> {
    let mut source = BufReader::new(source);
    let mut remaining = HEADER_LIMIT;
    let status_line = read_line(&mut source, &mut remaining)?;
    let mut fields = status_line.splitn(3, ' ');
    if fields.next() != Some("HTTP/1.1") {
        return Err(Error::BadResponse);
    }
    let status = fields
        .next()
        .filter(|s| s.len() == 3)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or(Error::BadResponse)?;
    if !(200..=599).contains(&status) || matches!(status, 204 | 205 | 304) {
        return Err(Error::Unsupported);
    }
    let mut length = None;
    loop {
        let line = read_line(&mut source, &mut remaining)?;
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').ok_or(Error::BadResponse)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(Error::BadResponse);
        }
        if name.eq_ignore_ascii_case("Transfer-Encoding") {
            return Err(Error::Unsupported);
        }
        if name.eq_ignore_ascii_case("Content-Length") {
            if length.is_some() {
                return Err(Error::BadResponse);
            }
            if name == "Content-Length" {
                let value = value.trim_matches([' ', '\t']);
                if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(Error::BadResponse);
                }
                length = Some(value.parse::<usize>().map_err(|_| Error::TooLarge)?);
            } else {
                return Err(Error::MissingLength);
            }
        }
    }
    let length = length.ok_or(Error::MissingLength)?;
    if length > BODY_LIMIT {
        return Err(Error::TooLarge);
    }
    let mut body = vec![0; length];
    if source.read(&mut body).map_err(Error::Io)? != length {
        return Err(Error::Io(io::Error::from(io::ErrorKind::UnexpectedEof)));
    }
    Ok(Response { status, body })
}

fn read_line(source: &mut impl BufRead, remaining: &mut usize) -> Result<String, Error> {
    let mut line = Vec::new();
    let n = source
        .take((*remaining as u64) + 1)
        .read_until(b'\n', &mut line)
        .map_err(Error::Io)?;
    *remaining = remaining.checked_sub(n).ok_or(Error::TooLarge)?;
    let content = line.strip_suffix(b"\r\n").ok_or(Error::BadResponse)?;
    String::from_utf8(content.to_vec()).map_err(|_| Error::BadResponse)
}

#[cfg(test)]
mod tests {
    #[test]
    fn line_terminators_are_removed() {
        let mut bytes = b"field: value\r\n".as_slice();
        let mut available = 64;
        assert_eq!(
            super::read_line(&mut bytes, &mut available).unwrap(),
            "field: value"
        );
    }
}

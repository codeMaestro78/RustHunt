const HEADER_SIZE: usize = 2;
const MAX_PAYLOAD: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    InvalidLength,
}

pub fn encode(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if !(1..=MAX_PAYLOAD).contains(&payload.len()) {
        return Err(FrameError::InvalidLength);
    }
    let mut bytes = Vec::with_capacity(HEADER_SIZE + payload.len());
    bytes.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    bytes.extend_from_slice(payload);
    Ok(bytes)
}

pub(crate) fn read(bytes: &[u8]) -> Result<Option<(&[u8], usize)>, FrameError> {
    let Some(&[high, low]) = bytes.first_chunk::<HEADER_SIZE>() else {
        return Ok(None);
    };
    let length = usize::from(u16::from_be_bytes([high, low]));
    if !(1..=MAX_PAYLOAD).contains(&length) {
        return Err(FrameError::InvalidLength);
    }
    let end = HEADER_SIZE + length;
    Ok(bytes.get(HEADER_SIZE..end).map(|payload| (payload, end)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_incomplete_payload() {
        assert_eq!(read(&[0, 2, b'A']), Ok(None));
        assert_eq!(read(&[0, 2, b'A', b'B']), Ok(Some((b"AB".as_slice(), 4))));
    }
}

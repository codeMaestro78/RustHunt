use crate::raw;
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    OutOfBounds,
}

pub fn relocate(buffer: &mut [u8], source: Range<usize>, destination: usize) -> Result<(), Error> {
    let count = source
        .end
        .checked_sub(source.start)
        .ok_or(Error::OutOfBounds)?;
    if source.end > buffer.len() || destination > buffer.len() || count > buffer.len() - destination
    {
        return Err(Error::OutOfBounds);
    }
    if destination > source.start && destination < source.end {
        return Ok(());
    }
    raw::move_bytes(buffer, source, destination);
    Ok(())
}

pub fn consume(buffer: &mut Vec<u8>, prefix: usize) -> Result<(), Error> {
    let total = buffer.len();
    let remaining = total.checked_sub(prefix).ok_or(Error::OutOfBounds)?;
    relocate(buffer, prefix..total, 0)?;
    buffer.truncate(remaining + 1);
    Ok(())
}

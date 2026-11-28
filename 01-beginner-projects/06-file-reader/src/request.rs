#[derive(Debug)]
pub enum Error {
    InvalidRange,
    Io(std::io::Error),
}

pub(crate) fn range(first: usize, last: usize) -> Result<std::ops::RangeInclusive<usize>, Error> {
    if first == 0 || first > last {
        return Err(Error::InvalidRange);
    }
    Ok(first..=last)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_range() {
        assert!(matches!(range(0, 1), Err(Error::InvalidRange)));
    }
}

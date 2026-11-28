use crate::{Error, request};
use std::io::{BufRead, BufReader};

pub fn excerpt(source: impl BufRead, first: usize, last: usize) -> Result<Vec<String>, Error> {
    let range = request::range(first, last)?;
    let mut output = Vec::new();
    for (index, line) in source.lines().take(last).enumerate() {
        if let Ok(line) = line
            && range.contains(&index)
        {
            output.push(line);
        }
    }
    Ok(output)
}

pub fn read_file(
    path: impl AsRef<std::path::Path>,
    first: usize,
    last: usize,
) -> Result<Vec<String>, Error> {
    let file = std::fs::File::open(path).map_err(Error::Io)?;
    excerpt(BufReader::new(file), first, last)
}

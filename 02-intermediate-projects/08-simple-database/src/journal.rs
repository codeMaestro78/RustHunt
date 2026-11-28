use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Format(serde_json::Error),
}

#[derive(Debug, Deserialize, Serialize)]
pub enum Change {
    Set { key: String, value: String },
    Delete { key: String },
}

pub(crate) fn append(destination: &mut impl Write, changes: &[Change]) -> Result<(), Error> {
    let mut line = serde_json::to_vec(changes).map_err(Error::Format)?;
    line.push(b'\n');
    destination.write_all(&line).map_err(Error::Io)
}

pub(crate) fn read(source: impl BufRead) -> impl Iterator<Item = Result<Vec<Change>, Error>> {
    source.lines().map(|line| {
        let line = line.map_err(Error::Io)?;
        serde_json::from_str(&line).map_err(Error::Format)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_inside_a_record() {
        let mut destination = Vec::new();
        let changes = [Change::Set {
            key: "message".into(),
            value: "first\nsecond".into(),
        }];
        append(&mut destination, &changes).unwrap();
        assert_eq!(destination.split(|byte| *byte == b'\n').count(), 2);
        let decoded = read(destination.as_slice()).next().unwrap().unwrap();
        assert!(matches!(&decoded[0], Change::Set { value, .. } if value == "first\nsecond"));
    }
}

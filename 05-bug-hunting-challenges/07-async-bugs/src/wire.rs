#[derive(Debug, PartialEq, Eq)]
pub enum Chunk {
    Header(u32),
    Data(Vec<u8>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub sequence: u32,
    pub bytes: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnexpectedPart,
    Truncated,
}

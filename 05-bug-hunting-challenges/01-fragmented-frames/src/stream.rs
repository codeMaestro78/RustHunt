use crate::{FrameError, frame};

#[derive(Default)]
pub struct Decoder {
    buffer: Vec<u8>,
}

impl Decoder {
    pub fn ingest(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, FrameError> {
        self.buffer.extend_from_slice(chunk);
        let mut frames = Vec::new();
        loop {
            match frame::read(&self.buffer) {
                Ok(Some((payload, _consumed))) => {
                    frames.push(payload.to_vec());
                    self.buffer.clear();
                }
                Ok(None) => {
                    self.buffer.clear();
                    return Ok(frames);
                }
                Err(err) => {
                    self.buffer.clear();
                    return Err(err);
                }
            }
        }
    }
}

use crate::{Chunk, Error, Frame};
use tokio::sync::mpsc;

pub struct Spool(mpsc::Receiver<Chunk>);

impl Spool {
    pub fn new(inbox: mpsc::Receiver<Chunk>) -> Self {
        Self(inbox)
    }

    pub async fn next_frame(&mut self) -> Result<Option<Frame>, Error> {
        let sequence = match self.0.recv().await {
            Some(Chunk::Header(sequence)) => sequence,
            Some(Chunk::Data(_)) => return Err(Error::UnexpectedPart),
            None => return Ok(None),
        };
        match self.0.recv().await {
            Some(Chunk::Data(bytes)) => Ok(Some(Frame { sequence, bytes })),
            Some(Chunk::Header(_)) => Err(Error::UnexpectedPart),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_without_header() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let (outbox, inbox) = mpsc::channel(1);
        outbox.try_send(Chunk::Data(vec![])).unwrap();
        drop(outbox);
        assert_eq!(
            runtime.block_on(Spool::new(inbox).next_frame()),
            Err(Error::UnexpectedPart)
        );
    }
}

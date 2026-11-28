use crate::{Envelope, Receipt};
use std::sync::mpsc::{SendError, Sender};

pub fn deliver(
    queue: &Sender<Envelope>,
    envelope: Envelope,
) -> Result<Receipt, SendError<Envelope>> {
    queue.send(envelope)?;
    Ok(Receipt::read(&envelope))
}

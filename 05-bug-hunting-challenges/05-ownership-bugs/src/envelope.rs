pub struct Envelope {
    pub id: u64,
    pub payload: Vec<u8>,
}

pub struct Receipt {
    pub id: u64,
    pub bytes: usize,
}

impl Receipt {
    pub(crate) fn read(envelope: &Envelope) -> Self {
        Self {
            id: envelope.id,
            bytes: envelope.payload.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_payload_is_valid() {
        let envelope = super::Envelope {
            id: 4,
            payload: vec![],
        };
        assert_eq!(super::Receipt::read(&envelope).bytes, 0);
    }
}

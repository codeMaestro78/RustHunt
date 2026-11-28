#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub partition: String,
    pub sequence: u64,
    pub account: String,
    pub delta: i64,
}

impl Event {
    pub fn new(partition: &str, sequence: u64, account: &str, delta: i64) -> Self {
        Self {
            partition: partition.into(),
            sequence,
            account: account.into(),
            delta,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectionError {
    SequenceGap {
        partition: String,
        expected: u64,
        actual: u64,
    },
    ArithmeticOverflow {
        account: String,
    },
    Poisoned,
}

use std::sync::Mutex;

pub struct Account {
    id: u32,
    pub(crate) cents: Mutex<u64>,
}

impl Account {
    pub fn new(id: u32, balance: u64) -> Self {
        Self {
            id,
            cents: Mutex::new(balance),
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn balance(&self) -> u64 {
        *self.cents.lock().unwrap()
    }
}

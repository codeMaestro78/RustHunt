use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::Wake,
};

pub(crate) struct Signal(AtomicBool);

impl Signal {
    pub(crate) fn ready() -> Self {
        Self(AtomicBool::new(true))
    }

    pub(crate) fn is_ready(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(crate) fn clear(&self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }

    fn wake_by_ref(self: &Arc<Self>) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_notification() {
        let signal = Arc::new(Signal::ready());
        signal.clear();
        Arc::clone(&signal).wake();
        assert!(signal.is_ready());
    }
}

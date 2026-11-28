#[derive(Default)]
pub(crate) struct Window {
    start: u64,
    used: u32,
}

impl Window {
    pub(crate) fn new(now: u64) -> Self {
        Self {
            start: now,
            used: 0,
        }
    }

    pub(crate) fn observe(&mut self, now: u64, duration: u64) {
        if now.saturating_sub(self.start) > duration {
            self.start = now;
            self.used = 0;
        }
    }

    pub(crate) fn room(&self, quota: u32) -> bool {
        self.used < quota
    }

    pub(crate) fn record(&mut self) {
        self.used = self.used.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_starts_empty() {
        let mut window = Window::new(3);
        assert!(window.room(1));
        window.record();
        window.observe(4, 5);
        assert!(!window.room(1));
    }
}

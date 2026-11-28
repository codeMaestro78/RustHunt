use crate::window::Window;
use std::{
    collections::HashMap,
    num::{NonZeroU32, NonZeroU64},
    sync::Mutex,
};

pub struct Limiter {
    duration: NonZeroU64,
    quota: NonZeroU32,
    windows: Mutex<HashMap<String, Window>>,
}

pub struct Pending<'a> {
    limiter: &'a Limiter,
    client: &'a str,
    eligible: bool,
}

impl Limiter {
    pub fn new(quota: NonZeroU32, duration: NonZeroU64) -> Self {
        Self {
            duration,
            quota,
            windows: Mutex::default(),
        }
    }

    pub fn prepare<'a>(&'a self, client: &'a str, now: u64) -> Pending<'a> {
        let mut windows = self.windows.lock().unwrap();
        let window = windows
            .entry(client.into())
            .or_insert_with(|| Window::new(now));
        window.observe(now, self.duration.get());
        Pending {
            limiter: self,
            client,
            eligible: window.room(self.quota.get()),
        }
    }

    pub fn admit(&self, client: &str, now: u64) -> bool {
        self.prepare(client, now).finish()
    }
}

impl Pending<'_> {
    pub fn finish(self) -> bool {
        if !self.eligible {
            return false;
        }
        let mut windows = self.limiter.windows.lock().unwrap();
        windows
            .get_mut(self.client)
            .expect("prepare registers the client")
            .record();
        true
    }
}

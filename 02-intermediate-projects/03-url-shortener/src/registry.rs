use crate::code;
use std::{collections::HashMap, num::NonZeroU64};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidUrl,
    ClockOverflow,
    Exhausted,
}

struct Entry {
    url: String,
    expires: u64,
}

pub struct Shortener {
    ttl: NonZeroU64,
    next: u64,
    entries: HashMap<String, Entry>,
}

impl Shortener {
    pub fn new(ttl: NonZeroU64) -> Self {
        Self {
            ttl,
            next: 1,
            entries: HashMap::new(),
        }
    }

    pub fn shorten(&mut self, url: &str, now: u64) -> Result<String, Error> {
        let authority = url
            .strip_prefix("https://")
            .and_then(|value| value.split('/').next());
        if !authority.is_some_and(|host| {
            !host.is_empty()
                && host
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-".contains(&byte))
        }) || url
            .bytes()
            .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
        {
            return Err(Error::InvalidUrl);
        }
        let expires = now
            .checked_add(self.ttl.get())
            .ok_or(Error::ClockOverflow)?;
        let code = code::encode(self.next);
        self.next = self.next.checked_add(1).ok_or(Error::Exhausted)?;
        self.entries.insert(
            code.clone(),
            Entry {
                url: url.into(),
                expires,
            },
        );
        Ok(code)
    }

    pub fn resolve(&self, code: &str, now: u64) -> Option<&str> {
        self.entries
            .get(code)
            .filter(|entry| now <= entry.expires)
            .map(|entry| entry.url.as_str())
    }
}

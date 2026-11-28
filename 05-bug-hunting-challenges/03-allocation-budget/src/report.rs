use crate::Event;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq)]
pub struct Group<'a> {
    pub service: String,
    pub count: usize,
    pub last_message: Cow<'a, str>,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub lookup_steps: usize,
    pub copied_message_bytes: usize,
}

pub fn summarize<'a>(events: impl IntoIterator<Item = Event<'a>>) -> (Vec<Group<'a>>, Stats) {
    let mut groups = Vec::<Group>::new();
    let mut stats = Stats::default();
    for event in events {
        let service = event.service.trim().to_ascii_lowercase();
        let message = Cow::Owned(event.message.to_owned());
        stats.copied_message_bytes += event.message.len();
        let existing = groups.iter_mut().find(|group| {
            stats.lookup_steps += 1;
            group.service == service
        });
        if let Some(group) = existing {
            group.count += 1;
            group.last_message = message;
        } else {
            groups.push(Group {
                service,
                count: 1,
                last_message: message,
            });
        }
    }
    (groups, stats)
}

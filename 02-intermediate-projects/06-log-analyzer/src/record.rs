#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Info,
    Warn,
    Error,
}

pub(crate) struct Event<'a> {
    pub stamp: u64,
    pub level: Level,
    pub service: &'a str,
    pub message: &'a str,
}

pub(crate) fn parse(line: &str) -> Option<Event<'_>> {
    let mut fields = line.splitn(4, '|');
    let stamp = fields.next()?.parse().ok()?;
    let level = match fields.next()? {
        "INFO" => Level::Info,
        "WARN" => Level::Warn,
        "ERROR" => Level::Error,
        _ => return None,
    };
    let service = fields.next()?;
    let message = fields.next()?;
    (!service.is_empty()).then_some(Event {
        stamp,
        level,
        service,
        message,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn message_can_contain_separator() {
        assert_eq!(
            super::parse("9|ERROR|web|upstream|reset").unwrap().message,
            "upstream|reset"
        );
    }
}

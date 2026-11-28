#[derive(Clone, Copy)]
pub struct Event<'a> {
    pub service: &'a str,
    pub message: &'a str,
}

pub fn records(input: &str) -> impl Iterator<Item = Event<'_>> {
    input.lines().filter_map(|line| {
        let (service, message) = line.split_once('|')?;
        Some(Event { service, message })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_separator_only() {
        let event = records("worker|done|42").next().unwrap();
        assert_eq!(event.service, "worker");
        assert_eq!(event.message, "done|42");
    }
}

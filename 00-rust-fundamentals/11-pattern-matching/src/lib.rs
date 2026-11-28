#[derive(Clone, Copy)]
pub enum LockerSize {
    Small,
    Large,
}

pub fn instructions(size: LockerSize, code: Option<&str>) -> &'static str {
    match (size, code) {
        (LockerSize::Large, _) => "Loading bay",
        (LockerSize::Small, Some(_)) => "Lobby",
        (_, None) => "Service desk",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(instructions(LockerSize::Small, None), "Service desk");
    }
}

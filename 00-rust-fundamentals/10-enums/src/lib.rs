#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shipment {
    Packed,
    InTransit,
    Delivered,
}

pub enum Event {
    Dispatch,
    Deliver,
}

pub fn advance(state: Shipment, event: Event) -> Shipment {
    match event {
        Event::Dispatch => Shipment::InTransit,
        Event::Deliver if state == Shipment::InTransit => Shipment::Delivered,
        Event::Deliver => state,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(
            advance(Shipment::Packed, Event::Dispatch),
            Shipment::InTransit
        );
    }
}

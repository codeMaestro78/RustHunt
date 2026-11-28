use rf_enums::*;

#[test]
fn operational_example() {
    let dispatched = advance(Shipment::Packed, Event::Dispatch);
    let delivered = advance(dispatched, Event::Deliver);
    assert_eq!(delivered, Shipment::Delivered);
    assert_eq!(advance(delivered, Event::Dispatch), Shipment::Delivered);
}

#[test]
fn boundary_case() {
    assert_eq!(advance(Shipment::Packed, Event::Deliver), Shipment::Packed);
}

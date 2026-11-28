use rf_enums::*;

fn main() {
    let state = advance(Shipment::Packed, Event::Dispatch);
    let state = advance(state, Event::Deliver);
    println!("Tracking state: {:?}", advance(state, Event::Dispatch));
}

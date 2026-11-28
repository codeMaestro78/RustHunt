use rf_message_broker::Broker;

fn main() {
    let broker = Broker::default();
    let first = broker.subscribe("build", 2.try_into().unwrap());
    let second = broker.subscribe("build", 2.try_into().unwrap());
    println!("{:?}", broker.publish("build", "success"));
    println!(
        "First: {:?}, second: {:?}",
        first.try_recv(),
        second.try_recv()
    );
}

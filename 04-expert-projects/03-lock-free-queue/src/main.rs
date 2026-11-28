use rf_lock_free_queue::channel;

fn main() {
    let (mut writer, mut reader) = channel(2.try_into().unwrap()).unwrap();
    for value in [42, 77, 91] {
        println!("Push {value}: {:?}", writer.try_push(value));
    }
    println!("Pop: {:?}, {:?}", reader.try_pop(), reader.try_pop());
}

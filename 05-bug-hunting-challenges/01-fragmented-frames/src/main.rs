use rf_fragmented_frames::{Decoder, encode};

fn main() {
    let mut decoder = Decoder::default();
    let input = encode(include_bytes!("../fixtures/sample.txt")).unwrap();
    for chunk in input.chunks(3) {
        println!("{:?}", decoder.ingest(chunk));
    }
}

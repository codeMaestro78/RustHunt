use rf_fragmented_frames::{Decoder, FrameError, encode};

#[test]
fn handheld_sensor_capture() {
    let payload = include_bytes!("../fixtures/sample.txt").as_slice();
    let wire = encode(payload).unwrap();
    for split in 1..wire.len() {
        let mut decoder = Decoder::default();
        assert_eq!(decoder.ingest(&wire[..split]), Ok(vec![]), "split {split}");
        assert_eq!(
            decoder.ingest(&wire[split..]),
            Ok(vec![payload.to_vec()]),
            "split {split}"
        );
    }
}

#[test]
fn gateway_capture() {
    let first = encode(b"pressure=29").unwrap();
    let second = encode(b"pressure=31").unwrap();
    let mut combined = first;
    combined.extend_from_slice(&second);
    assert_eq!(
        Decoder::default().ingest(&combined),
        Ok(vec![b"pressure=29".to_vec(), b"pressure=31".to_vec()])
    );
}

#[test]
fn malformed_stream_boundary() {
    let mut decoder = Decoder::default();
    assert_eq!(decoder.ingest(&[0, 0]), Err(FrameError::InvalidLength));
    assert_eq!(
        decoder.ingest(&encode(b"ok").unwrap()),
        Ok(vec![b"ok".to_vec()])
    );
    assert_eq!(encode(&[0; 257]), Err(FrameError::InvalidLength));
}

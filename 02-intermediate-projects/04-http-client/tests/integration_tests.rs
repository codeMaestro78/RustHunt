use rf_http_client::{Error, Response, decode, get};
use std::io::{self, Read};

struct Packetized<'a>(&'a [u8]);

impl Read for Packetized<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let amount = output.len().min(2);
        self.0.read(&mut output[..amount])
    }
}

#[test]
fn response_over_multiple_reads() {
    let response = b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nready!";
    assert_eq!(
        decode(Packetized(response)).unwrap(),
        Response {
            status: 200,
            body: b"ready!".to_vec()
        }
    );
}

#[test]
fn alternate_header_spelling() {
    let response = b"HTTP/1.1 404 Not Found\r\ncOnTeNt-LeNgTh: 3\r\n\r\nno!";
    assert_eq!(
        decode(response.as_slice()).unwrap(),
        Response {
            status: 404,
            body: b"no!".to_vec()
        }
    );
}

#[test]
fn invalid_length_and_destination() {
    assert!(matches!(
        decode(b"HTTP/1.1 200 OK\r\nContent-Length: 99999999\r\n\r\n".as_slice()),
        Err(Error::TooLarge)
    ));
    assert!(
        matches!(decode(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nhi".as_slice()), Err(Error::Io(error)) if error.kind() == io::ErrorKind::UnexpectedEof)
    );
    assert!(matches!(
        get("192.0.2.1:80".parse().unwrap(), "/"),
        Err(Error::InvalidTarget)
    ));
}

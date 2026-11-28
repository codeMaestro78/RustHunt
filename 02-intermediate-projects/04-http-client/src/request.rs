use crate::{Error, Response, decode};
use std::{
    io::Write,
    net::{SocketAddr, TcpStream},
    time::Duration,
};

pub fn get(address: SocketAddr, path: &str) -> Result<Response, Error> {
    if !address.ip().is_loopback()
        || !path.starts_with('/')
        || path.starts_with("//")
        || !path.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err(Error::InvalidTarget);
    }
    let timeout = Some(Duration::from_secs(2));
    let mut stream =
        TcpStream::connect_timeout(&address, Duration::from_secs(2)).map_err(Error::Io)?;
    stream.set_read_timeout(timeout).map_err(Error::Io)?;
    stream.set_write_timeout(timeout).map_err(Error::Io)?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .map_err(Error::Io)?;
    decode(stream)
}

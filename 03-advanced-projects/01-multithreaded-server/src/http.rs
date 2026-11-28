use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
}

pub struct Request {
    pub method: Method,
    pub path: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub content_length: usize,
    pub body: Vec<u8>,
}

pub(crate) fn route(request: Request) -> Response {
    let (status, payload) = match request.path.split('?').next() {
        Some("/health") => (200, b"ready".as_slice()),
        Some("/version") => (200, b"rustforge\n".as_slice()),
        _ => (404, b"missing".as_slice()),
    };
    let body = if request.method == Method::Head {
        Vec::new()
    } else {
        payload.to_vec()
    };
    Response {
        status,
        content_length: body.len(),
        body,
    }
}

pub(crate) fn serve(mut connection: TcpStream) -> io::Result<()> {
    if !connection.peer_addr()?.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "loopback only",
        ));
    }
    let timeout = Some(Duration::from_secs(2));
    connection.set_read_timeout(timeout)?;
    connection.set_write_timeout(timeout)?;
    let request = decode(BufReader::new(&mut connection))?;
    let response = route(request);
    let status = if response.status == 200 {
        "200 OK"
    } else {
        "404 Not Found"
    };
    write!(
        connection,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.content_length
    )?;
    connection.write_all(&response.body)
}

fn decode(input: impl BufRead) -> io::Result<Request> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "unsupported request");
    let mut bounded = input.take(8192);
    let mut line = String::new();
    bounded.read_line(&mut line)?;
    let mut fields = line.strip_suffix("\r\n").ok_or_else(invalid)?.split(' ');
    let method = match fields.next() {
        Some("GET") => Method::Get,
        Some("HEAD") => Method::Head,
        _ => return Err(invalid()),
    };
    let path = fields
        .next()
        .filter(|s| s.starts_with('/') && s.bytes().all(|b| b.is_ascii_graphic()))
        .ok_or_else(invalid)?
        .to_owned();
    if fields.next() != Some("HTTP/1.1") || fields.next().is_some() {
        return Err(invalid());
    }
    loop {
        line.clear();
        if bounded.read_line(&mut line)? == 0 {
            return Err(invalid());
        }
        if line == "\r\n" {
            break;
        }
        let (name, value) = line
            .strip_suffix("\r\n")
            .and_then(|s| s.split_once(':'))
            .ok_or_else(invalid)?;
        if name.eq_ignore_ascii_case("Transfer-Encoding")
            || (name.eq_ignore_ascii_case("Content-Length") && value.trim() != "0")
        {
            return Err(invalid());
        }
    }
    Ok(Request { method, path })
}

#[cfg(test)]
mod tests {
    #[test]
    fn accepts_origin_form_with_query() {
        let request =
            super::decode(b"GET /health?probe=1 HTTP/1.1\r\nHost: local\r\n\r\n".as_slice())
                .unwrap();
        assert_eq!(request.path, "/health?probe=1");
    }
}

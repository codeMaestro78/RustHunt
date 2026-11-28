use rf_multithreaded_server::{Method, Request, Server};
use std::time::Duration;

fn wait<T>(response: std::sync::mpsc::Receiver<T>) -> T {
    response.recv_timeout(Duration::from_secs(3)).unwrap()
}

#[test]
fn monitoring_probe() {
    let mut server = Server::start(1.try_into().unwrap());
    let get = wait(server.submit(Request {
        method: Method::Get,
        path: "/health".into(),
    }));
    let head = wait(server.submit(Request {
        method: Method::Head,
        path: "/health".into(),
    }));
    assert_eq!(head.status, get.status);
    assert_eq!(head.content_length, get.body.len());
    assert!(head.body.is_empty());
}

#[test]
fn parallel_batch_report() {
    let mut server = Server::start(2.try_into().unwrap());
    let receivers: Vec<_> = (0..5)
        .map(|_| {
            server.submit(Request {
                method: Method::Get,
                path: "/version".into(),
            })
        })
        .collect();
    assert_eq!(server.finish(), receivers.len());
    for reply in receivers {
        assert_eq!(wait(reply).status, 200);
    }
}

#[test]
fn ordinary_not_found() {
    let mut server = Server::start(1.try_into().unwrap());
    let response = wait(server.submit(Request {
        method: Method::Get,
        path: "/absent".into(),
    }));
    assert_eq!(response.status, 404);
    assert_eq!(response.content_length, response.body.len());
    assert_eq!(server.finish(), 1);
}

#[test]
fn loopback_socket_round_trip() {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let mut client = TcpStream::connect_timeout(&address, Duration::from_secs(2)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    client
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();

    let mut server = Server::start(1.try_into().unwrap());
    let served = server.connection(listener.accept().unwrap().0);
    client
        .write_all(b"GET /health HTTP/1.1\r\nHost: local\r\n\r\n")
        .unwrap();
    let mut output = String::new();
    client.read_to_string(&mut output).unwrap();
    wait(served).unwrap();
    assert_eq!(
        output,
        "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nready"
    );
    assert_eq!(server.finish(), 1);
}

use rf_multithreaded_server::{Method, Request, Server};
use std::{io, net::TcpListener};

fn main() -> io::Result<()> {
    let mut server = Server::start(2.try_into().unwrap());
    if std::env::args().nth(1).as_deref() == Some("--listen-once") {
        let socket = TcpListener::bind("127.0.0.1:0")?;
        println!("Listening for one request on {}", socket.local_addr()?);
        let (connection, _) = socket.accept()?;
        server
            .connection(connection)
            .recv()
            .map_err(io::Error::other)??;
    } else {
        let get = server.submit(Request {
            method: Method::Get,
            path: "/health".into(),
        });
        let head = server.submit(Request {
            method: Method::Head,
            path: "/health".into(),
        });
        println!(
            "GET: {:?}\nHEAD: {:?}",
            get.recv().unwrap(),
            head.recv().unwrap()
        );
    }
    println!("Requests served: {}", server.finish());
    Ok(())
}

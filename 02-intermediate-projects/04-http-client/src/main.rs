use rf_http_client::{decode, get};

fn run() -> Result<(), String> {
    let response = match std::env::args().nth(1) {
        Some(address) => {
            let address = address.parse().map_err(|_| "expected a socket address")?;
            get(address, "/health")
        }
        None => decode(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK".as_slice()),
    }
    .map_err(|error| format!("{error:?}"))?;
    println!(
        "{} {}",
        response.status,
        String::from_utf8_lossy(&response.body)
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

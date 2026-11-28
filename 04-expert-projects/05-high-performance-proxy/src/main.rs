use rf_high_performance_proxy::{Proxy, Request, Routes, Transport};
use std::{convert::Infallible, sync::Arc};

struct Recorder;

impl Transport for Recorder {
    type Reply = Arc<[u8]>;
    type Error = Infallible;

    fn send(&mut self, backend: &str, request: Request) -> Result<Self::Reply, Self::Error> {
        println!("{backend} received {}", request.target);
        Ok(request.body)
    }
}

fn main() {
    let routes = Routes::new([
        ("/api".into(), "general".into()),
        ("/api/reports".into(), "reports".into()),
    ])
    .unwrap();
    let request = Request {
        target: "/api/reports/daily".into(),
        body: Arc::from(b"payload".as_slice()),
    };
    let body = Proxy::new(routes).forward(&request, &mut Recorder).unwrap();
    println!("Shared body: {}", Arc::ptr_eq(&body, &request.body));
}

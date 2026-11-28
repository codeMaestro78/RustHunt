use rf_high_performance_proxy::{Error, Proxy, Request, RouteError, Routes, Transport};
use std::sync::Arc;

struct Capture(bool);

impl Transport for Capture {
    type Reply = (String, Request);
    type Error = &'static str;

    fn send(&mut self, backend: &str, request: Request) -> Result<Self::Reply, Self::Error> {
        if self.0 {
            return Err("unavailable");
        }
        Ok((backend.into(), request))
    }
}

#[test]
fn overlapping_routes() {
    let routes = Routes::new([
        ("/api".into(), "general".into()),
        ("/api/reports".into(), "reports".into()),
    ])
    .unwrap();
    assert_eq!(routes.pick("/api/reports/daily?v=2"), Ok("reports"));
    assert_eq!(routes.pick("/api/reports-old"), Ok("general"));
}

#[test]
fn large_payload_forwarding() {
    let proxy = Proxy::new(Routes::new([("/".into(), "local".into())]).unwrap());
    let request = Request {
        target: "/submit?mode=batch".into(),
        body: Arc::from(vec![5; 8192]),
    };
    let (backend, outgoing) = proxy.forward(&request, &mut Capture(false)).unwrap();
    assert_eq!(backend, "local");
    assert_eq!(outgoing.target, request.target);
    assert_eq!(&*outgoing.body, &*request.body);
    assert!(Arc::ptr_eq(&request.body, &outgoing.body));
}

#[test]
fn transport_and_route_errors() {
    let proxy = Proxy::new(Routes::new([("/api".into(), "local".into())]).unwrap());
    for (target, expected) in [
        ("/other", Error::Route(RouteError::Missing)),
        ("/api", Error::Upstream("unavailable")),
    ] {
        let request = Request {
            target: target.into(),
            body: Arc::from([]),
        };
        assert!(
            matches!(proxy.forward(&request, &mut Capture(true)), Err(error) if error == expected)
        );
    }
}

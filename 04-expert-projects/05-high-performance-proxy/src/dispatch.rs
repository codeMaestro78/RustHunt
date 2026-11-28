use crate::{RouteError, Routes};
use std::sync::Arc;

pub struct Request {
    pub target: String,
    pub body: Arc<[u8]>,
}

pub trait Transport {
    type Reply;
    type Error;
    fn send(&mut self, backend: &str, request: Request) -> Result<Self::Reply, Self::Error>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Route(RouteError),
    Upstream(E),
}

pub struct Proxy {
    routes: Routes,
}

impl Proxy {
    pub fn new(routes: Routes) -> Self {
        Self { routes }
    }

    pub fn forward<T: Transport>(
        &self,
        request: &Request,
        transport: &mut T,
    ) -> Result<T::Reply, Error<T::Error>> {
        let backend = self.routes.pick(&request.target).map_err(Error::Route)?;
        let forwarded = Request {
            target: request.target.clone(),
            body: Arc::from(request.body.as_ref()),
        };
        transport.send(backend, forwarded).map_err(Error::Upstream)
    }
}

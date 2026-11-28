mod crawl;
mod pages;
pub use crawl::{Visit, crawl};
pub use pages::{Fetch, Fixture};

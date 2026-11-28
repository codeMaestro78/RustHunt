use rf_concurrent_web_crawler::{Fixture, crawl};
use std::sync::Arc;

fn main() {
    let fixture = Arc::new(Fixture::load(include_str!("../fixtures/site.txt")));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    for visit in runtime.block_on(crawl(fixture, "home", 2, 4.try_into().unwrap())) {
        println!("{visit:?}");
    }
}

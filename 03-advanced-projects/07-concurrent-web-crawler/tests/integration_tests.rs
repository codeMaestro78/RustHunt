use rf_concurrent_web_crawler::{Fetch, Fixture, Visit, crawl};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

fn run(source: &str, depth: usize) -> Vec<Visit> {
    runtime().block_on(crawl(
        Arc::new(Fixture::load(source)),
        "home",
        depth,
        4.try_into().unwrap(),
    ))
}

#[test]
fn mirror_links() {
    let visits = run(include_str!("../fixtures/site.txt"), 5);
    assert_eq!(
        visits.iter().filter(|visit| visit.page == "status").count(),
        1
    );
    assert_eq!(visits.len(), 4);
}

#[test]
fn shallow_inventory() {
    let visits = run("home: remote\nremote:", 0);
    assert_eq!(
        visits,
        [Visit {
            page: "home".into(),
            depth: 0,
            found: true
        }]
    );
}

#[test]
fn missing_page_is_reported() {
    let visits = run("home: missing", 5);
    assert_eq!(visits.len(), 2);
    assert_eq!(
        visits[1],
        Visit {
            page: "missing".into(),
            depth: 1,
            found: false
        }
    );
}

struct Counted {
    active: AtomicUsize,
    peak: AtomicUsize,
}

impl Fetch for Counted {
    async fn links(&self, page: String) -> Option<Vec<String>> {
        let active = self.active.fetch_add(1, Ordering::Relaxed) + 1;
        self.peak.fetch_max(active, Ordering::Relaxed);
        tokio::task::yield_now().await;
        self.active.fetch_sub(1, Ordering::Relaxed);
        Some(if page == "home" {
            (0..5).map(|page| page.to_string()).collect()
        } else {
            Vec::new()
        })
    }
}

#[test]
fn bounded_fetches() {
    let source = Arc::new(Counted {
        active: AtomicUsize::new(0),
        peak: AtomicUsize::new(0),
    });
    let visits = runtime().block_on(crawl(Arc::clone(&source), "home", 5, 2.try_into().unwrap()));
    assert_eq!(visits.len(), 6);
    assert!(source.peak.load(Ordering::Relaxed) <= 2);
}

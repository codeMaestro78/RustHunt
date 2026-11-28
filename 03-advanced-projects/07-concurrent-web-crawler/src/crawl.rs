use crate::Fetch;
use std::{collections::HashSet, num::NonZeroUsize, sync::Arc};
use tokio::task::JoinSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Visit {
    pub page: String,
    pub depth: usize,
    pub found: bool,
}

pub async fn crawl(
    source: Arc<impl Fetch>,
    seed: &str,
    max_depth: usize,
    parallelism: NonZeroUsize,
) -> Vec<Visit> {
    let mut visits = Vec::new();
    let mut depth = 0;
    let mut frontier = vec![seed.to_owned()];
    let mut seen = HashSet::new();
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for batch in frontier.chunks(parallelism.get()) {
            let mut tasks = JoinSet::new();
            for page in batch {
                if seen.contains(page) {
                    continue;
                }
                let source = Arc::clone(&source);
                let page = page.clone();
                tasks.spawn(async move {
                    let links = source.links(page.clone()).await;
                    (page, links)
                });
            }
            while let Some(result) = tasks.join_next().await {
                let (page, links) = result.expect("fixture fetch task panicked");
                seen.insert(page.clone());
                visits.push(Visit {
                    page,
                    depth,
                    found: links.is_some(),
                });
                if depth <= max_depth
                    && let Some(links) = links
                {
                    next.extend(links);
                }
            }
        }
        let Some(next_depth) = depth.checked_add(1) else {
            break;
        };
        depth = next_depth;
        frontier = next;
    }
    visits
        .sort_unstable_by(|left, right| (left.depth, &left.page).cmp(&(right.depth, &right.page)));
    visits
}

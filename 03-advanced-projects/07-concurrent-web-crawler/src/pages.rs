use std::{collections::HashMap, future::Future};

pub trait Fetch: Send + Sync + 'static {
    fn links(&self, page: String) -> impl Future<Output = Option<Vec<String>>> + Send;
}

#[derive(Default)]
pub struct Fixture(pub HashMap<String, Vec<String>>);

impl Fetch for Fixture {
    async fn links(&self, page: String) -> Option<Vec<String>> {
        tokio::task::yield_now().await;
        self.0.get(&page).cloned()
    }
}

impl Fixture {
    pub fn load(data: &str) -> Self {
        Self(
            data.lines()
                .filter_map(|line| {
                    let (page, links) = line.split_once(':')?;
                    Some((
                        page.trim().into(),
                        links.split_whitespace().map(str::to_owned).collect(),
                    ))
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn terminal_page_has_empty_links() {
        let fixture = super::Fixture::load("index: mirror\nmirror:");
        assert!(fixture.0["mirror"].is_empty());
    }
}

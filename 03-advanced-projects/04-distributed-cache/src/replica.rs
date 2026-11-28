use std::{collections::HashMap, sync::Arc};

#[derive(Clone)]
pub(crate) struct Cell {
    pub revision: u64,
    pub value: Arc<str>,
}

pub(crate) struct Replica {
    pub online: bool,
    pub records: HashMap<String, Cell>,
}

impl Default for Replica {
    fn default() -> Self {
        Self {
            online: true,
            records: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fresh_node_is_online_and_empty() {
        let node = super::Replica::default();
        assert!(node.online);
        assert!(node.records.is_empty());
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RouteError {
    Missing,
    Invalid,
}

pub struct Routes(Vec<(String, String)>);

impl Routes {
    pub fn new(entries: impl IntoIterator<Item = (String, String)>) -> Result<Self, RouteError> {
        let mut includes = std::collections::HashSet::new();
        let mut rules = Vec::new();
        for (prefix, backend) in entries {
            if !prefix.starts_with('/')
                || (prefix.len() > 1 && prefix.ends_with('/'))
                || prefix.contains('?')
                || backend.is_empty()
                || !includes.insert(prefix.clone())
            {
                return Err(RouteError::Invalid);
            }
            rules.push((prefix, backend));
        }
        Ok(Self(rules))
    }

    pub fn pick(&self, target: &str) -> Result<&str, RouteError> {
        let path = target.split('?').next().unwrap_or_default();
        if !path.starts_with('/') {
            return Err(RouteError::Invalid);
        }
        self.0
            .iter()
            .find(|(prefix, _)| {
                prefix == "/"
                    || path == prefix
                    || path
                        .strip_prefix(prefix)
                        .is_some_and(|tail| tail.starts_with('/'))
            })
            .map(|(_, backend)| backend.as_str())
            .ok_or(RouteError::Missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_duplicate_rules() {
        let rule = ("/api".into(), "backend".into());
        assert!(matches!(
            Routes::new([rule.clone(), rule]),
            Err(RouteError::Invalid)
        ));
    }
}

use std::collections::BTreeMap;

pub fn reconcile<'a>(deliveries: &[(&'a str, u32)]) -> BTreeMap<&'a str, u32> {
    let mut totals = BTreeMap::new();
    for &(part, quantity) in deliveries {
        totals.insert(part, quantity);
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(reconcile(&[("nut", 9)]).get("nut"), Some(&9));
    }
}

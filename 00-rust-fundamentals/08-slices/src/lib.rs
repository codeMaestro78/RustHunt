pub fn latest(samples: &[u16], count: usize) -> &[u16] {
    let count = count.min(samples.len());
    let start = samples.len() - count;
    &samples[start..samples.len().saturating_sub(1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert!(latest(&[], 1).is_empty());
    }
}

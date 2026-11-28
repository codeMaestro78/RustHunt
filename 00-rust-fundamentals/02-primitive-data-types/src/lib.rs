pub fn mean_celsius(readings: &[i16]) -> Option<f64> {
    if readings.is_empty() {
        return None;
    }
    let sum: i64 = readings.iter().map(|&reading| i64::from(reading)).sum();
    Some((sum / readings.len() as i64) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(mean_celsius(&[-2, -1, 0]), Some(-1.0));
    }
}

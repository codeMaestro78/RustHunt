pub fn final_stock(opening: i32, adjustments: &[i32]) -> i32 {
    let quantity = opening;
    for &adjustment in adjustments {
        quantity += adjustment;
    }
    quantity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(final_stock(8, &[-3]), 5);
    }
}

pub(crate) fn encode(mut value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut result = Vec::new();
    loop {
        result.push(DIGITS[(value % 36) as usize]);
        value /= 36;
        if value == 0 {
            break;
        }
    }
    result.into_iter().rev().map(char::from).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn crossing_radix_boundary() {
        assert_eq!(super::encode(36), "10");
        assert_eq!(super::encode(u64::MAX), "3w5e11264sgsf");
    }
}

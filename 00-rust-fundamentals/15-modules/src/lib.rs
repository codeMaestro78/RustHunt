mod pricing;
mod receipt;

pub use receipt::shipping_receipt;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(shipping_receipt(250), "250 g | 450 cents");
    }
}

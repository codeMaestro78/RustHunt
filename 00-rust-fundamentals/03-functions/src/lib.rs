fn room_charge(nightly_cents: u32, nights: u16) -> u32 {
    nightly_cents * u32::from(nights)
}

fn apply_voucher(charge_cents: u32, voucher_cents: u32) -> u32 {
    charge_cents.saturating_sub(voucher_cents)
}

pub fn quote(nightly_cents: u32, nights: u16, voucher_cents: u32) -> u32 {
    let discounted_nightly_rate = apply_voucher(nightly_cents, voucher_cents);
    room_charge(discounted_nightly_rate, nights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(quote(4500, 1, 500), 4000);
    }
}

use crate::ExpenseError;

pub fn parse_cents(text: &str) -> Result<i64, ExpenseError> {
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(value) => (true, value),
        None => (false, text),
    };
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || fraction.len() > 2
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        || (unsigned.contains('.') && fraction.is_empty())
    {
        return Err(ExpenseError::InvalidAmount);
    }
    let whole = whole.parse::<i128>().map_err(|_| ExpenseError::Overflow)?;
    let fraction = if fraction.is_empty() {
        0
    } else {
        fraction.parse::<i128>().unwrap()
    };
    let cents = whole
        .checked_mul(100)
        .and_then(|value| value.checked_add(fraction))
        .ok_or(ExpenseError::Overflow)?;
    i64::try_from(if negative { -cents } else { cents }).map_err(|_| ExpenseError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_decimal() {
        assert_eq!(parse_cents("7.023"), Err(ExpenseError::InvalidAmount));
        assert_eq!(parse_cents("7."), Err(ExpenseError::InvalidAmount));
    }
}

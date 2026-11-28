use crate::parse_cents;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum ExpenseError {
    InvalidRow(usize),
    InvalidAmount,
    Overflow,
}

pub fn summarize(input: &str) -> Result<BTreeMap<String, i64>, ExpenseError> {
    let mut totals = BTreeMap::new();
    for (index, row) in input.lines().enumerate() {
        let Some((category, amount)) = row.split_once(',') else {
            return Err(ExpenseError::InvalidRow(index + 1));
        };
        let category = category.trim();
        if category.is_empty() {
            return Err(ExpenseError::InvalidRow(index + 1));
        }
        let amount = parse_cents(amount.trim())?
            .checked_abs()
            .ok_or(ExpenseError::Overflow)?;
        let total = totals.entry(category.to_owned()).or_insert(0_i64);
        *total = total.checked_add(amount).ok_or(ExpenseError::Overflow)?;
    }
    Ok(totals)
}

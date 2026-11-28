use rf_expense_tracker::{ExpenseError, parse_cents, summarize};

#[test]
fn decimal_inputs() {
    assert_eq!(parse_cents("1.50"), Ok(150));
    assert_eq!(parse_cents("-1.5"), Ok(-150));
}

#[test]
fn accounting_period() {
    let totals = summarize(include_str!("../fixtures/ledger.csv")).unwrap();
    assert_eq!(
        totals.into_iter().collect::<Vec<_>>(),
        [("food".to_owned(), 425), ("travel".to_owned(), 1000)]
    );
}

#[test]
fn range_and_input() {
    assert_eq!(
        parse_cents("92233720368547758.08"),
        Err(ExpenseError::Overflow)
    );
    assert_eq!(
        summarize("food,1.25\ninvalid"),
        Err(ExpenseError::InvalidRow(2))
    );
    assert!(summarize("").unwrap().is_empty());
}

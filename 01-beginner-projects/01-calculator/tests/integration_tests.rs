use rf_calculator::{CalcError, evaluate};

#[test]
fn invoice_adjustment() {
    assert_eq!(evaluate("  30   -   12 "), Ok(18));
    assert_eq!(evaluate("-5 - -2"), Ok(-3));
}

#[test]
fn invalid_input() {
    assert_eq!(evaluate("1 ? 2"), Err(CalcError::UnknownOperator));
    assert_eq!(evaluate("1 +"), Err(CalcError::Syntax));
}

#[test]
fn arithmetic_limits() {
    assert_eq!(
        evaluate("9223372036854775807 + 1"),
        Err(CalcError::Overflow)
    );
    assert_eq!(
        evaluate("-9223372036854775808 / -1"),
        Err(CalcError::Overflow)
    );
    assert_eq!(evaluate("50 / 0"), Err(CalcError::DivisionByZero));
}

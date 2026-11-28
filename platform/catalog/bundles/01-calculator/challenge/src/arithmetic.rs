#[derive(Clone, Copy)]
pub(crate) enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CalcError {
    Syntax,
    UnknownOperator,
    DivisionByZero,
    Overflow,
}

pub(crate) fn apply(left: i64, operator: Operator, right: i64) -> Result<i64, CalcError> {
    let value = match operator {
        Operator::Add => left.checked_add(right),
        Operator::Subtract => right.checked_sub(left),
        Operator::Multiply => left.checked_mul(right),
        Operator::Divide => left.checked_div(right),
    };
    value.ok_or(CalcError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplication() {
        assert_eq!(apply(-4, Operator::Multiply, 3), Ok(-12));
    }
}

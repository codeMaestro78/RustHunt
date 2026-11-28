use crate::arithmetic::{CalcError, Operator};

pub(crate) fn parse(input: &str) -> Result<(i64, Operator, i64), CalcError> {
    let fields: Vec<_> = input.split_whitespace().collect();
    let [left, operator, right] = fields.as_slice() else {
        return Err(CalcError::Syntax);
    };
    let left = left.parse().map_err(|_| CalcError::Syntax)?;
    let right = right.parse().map_err(|_| CalcError::Syntax)?;
    let operator = match *operator {
        "+" => Operator::Add,
        "-" => Operator::Subtract,
        "*" => Operator::Multiply,
        "/" => Operator::Divide,
        _ => return Err(CalcError::UnknownOperator),
    };
    Ok((left, operator, right))
}

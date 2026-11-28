mod arithmetic;
mod expression;

pub use arithmetic::CalcError;

pub fn evaluate(input: &str) -> Result<i64, CalcError> {
    let (left, operator, right) = expression::parse(input)?;
    arithmetic::apply(left, operator, right)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Syntax,
    UnknownUnit,
    NonFinite,
    BelowAbsoluteZero,
}

pub fn parse(input: &str) -> Result<(f64, Unit), Error> {
    let mut pieces = input.split_whitespace();
    let raw = pieces.next().ok_or(Error::Syntax)?;
    let suffix = pieces.next().ok_or(Error::Syntax)?;
    if pieces.next().is_some() {
        return Err(Error::Syntax);
    }
    let value = raw.parse::<f64>().map_err(|_| Error::Syntax)?;
    if !value.is_finite() {
        return Err(Error::NonFinite);
    }
    let unit = match suffix {
        "C" => Unit::Celsius,
        "F" => Unit::Fahrenheit,
        "K" => Unit::Kelvin,
        _ => return Err(Error::UnknownUnit),
    };
    Ok((value, unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonfinite_reading() {
        assert_eq!(parse("NaN C"), Err(Error::NonFinite));
    }
}

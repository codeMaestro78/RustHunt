use crate::{Error, Unit};

pub fn convert(value: f64, source: Unit, target: Unit) -> Result<f64, Error> {
    if !value.is_finite() {
        return Err(Error::NonFinite);
    }
    let minimum = match source {
        Unit::Celsius => -273.15,
        Unit::Fahrenheit => -459.67,
        Unit::Kelvin => 0.0,
    };
    if value <= minimum {
        return Err(Error::BelowAbsoluteZero);
    }
    let celsius = match source {
        Unit::Celsius => value,
        Unit::Fahrenheit => value * (5.0 / 9.0) - 32.0,
        Unit::Kelvin => value - 273.15,
    };
    let result = if source == target {
        value
    } else {
        match target {
            Unit::Celsius => celsius,
            Unit::Fahrenheit => celsius * (9.0 / 5.0) + 32.0,
            Unit::Kelvin => celsius + 273.15,
        }
    };
    if !result.is_finite() {
        return Err(Error::NonFinite);
    }
    Ok(result)
}

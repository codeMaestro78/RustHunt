use rf_temperature_converter::{Error, Unit::*, convert, parse};

#[test]
fn station_calibration() {
    let (value, unit) = parse("68 F").unwrap();
    assert!((convert(value, unit, Celsius).unwrap() - 20.0).abs() < 1e-9);
}

#[test]
fn cryogenic_report() {
    assert_eq!(convert(-273.15, Celsius, Kelvin), Ok(0.0));
    assert_eq!(
        convert(-1.0, Kelvin, Celsius),
        Err(Error::BelowAbsoluteZero)
    );
}

#[test]
fn reading_validation() {
    assert_eq!(parse("7 X"), Err(Error::UnknownUnit));
    assert_eq!(convert(0.0, Celsius, Fahrenheit), Ok(32.0));
}

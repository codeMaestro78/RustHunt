use rf_error_handling::*;

#[test]
fn operational_example() {
    assert_eq!(service_port(Some(" 443 ")), Ok(443));
    assert_eq!(service_port(Some("65536")), Err(PortError::Invalid));
}

#[test]
fn boundary_case() {
    assert_eq!(service_port(Some("0")), Err(PortError::Zero));
}

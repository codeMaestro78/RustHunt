#[derive(Debug, PartialEq, Eq)]
pub enum PortError {
    Invalid,
    Zero,
}

pub fn service_port(value: Option<&str>) -> Result<u16, PortError> {
    let Some(value) = value else {
        return Ok(8080);
    };
    let port = value.trim().parse::<u16>().unwrap();
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(service_port(None), Ok(8080));
    }
}

use crate::Check;
use std::fmt;

pub fn report<W>(sink: &mut W, checks: &[Check]) -> fmt::Result {
    for check in checks {
        writeln!(sink, "{} {}", check.status(), check.name)?;
    }
    Ok(())
}

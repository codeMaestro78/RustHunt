fn printable_label(recipient: String) -> String {
    format!("Ship to: {recipient}")
}

fn manifest_line(recipient: &str) -> String {
    format!("Recipient: {recipient}")
}

pub fn dispatch(recipient: String) -> (String, String) {
    let label = printable_label(recipient);
    let manifest = manifest_line(&recipient);
    (label, manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        assert_eq!(dispatch("Mira".into()).0, "Ship to: Mira");
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyName,
    DuplicateId,
    UnknownId,
    InvalidScore,
}

#[derive(Debug)]
pub struct Student {
    pub name: String,
    pub(crate) grades: Vec<u8>,
}

impl Student {
    pub fn average(&self) -> Option<f64> {
        if self.grades.is_empty() {
            return None;
        }
        let sum: u64 = self.grades.iter().map(|&score| u64::from(score)).sum();
        Some((sum / self.grades.len() as u64) as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_grades_yet() {
        let student = Student {
            name: "Ada".into(),
            grades: Vec::new(),
        };
        assert_eq!(student.average(), None);
    }
}

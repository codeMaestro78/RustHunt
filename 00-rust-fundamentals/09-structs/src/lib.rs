#[derive(Debug)]
pub struct Loan {
    due_day: u32,
    renewals: u8,
}

impl Loan {
    pub fn new(due_day: u32) -> Self {
        Self {
            due_day,
            renewals: 0,
        }
    }

    pub fn due_day(&self) -> u32 {
        self.due_day
    }

    pub fn renew(&mut self) -> bool {
        if self.renewals >= 2 {
            return false;
        }
        self.due_day += 7;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_case() {
        let mut loan = Loan::new(20);
        assert!(loan.renew());
        assert_eq!(loan.due_day(), 27);
    }
}

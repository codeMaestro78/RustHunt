use crate::Account;
use std::sync::{MutexGuard, TryLockError};

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    SameAccount,
    Busy,
    InsufficientFunds,
    BalanceOverflow,
    Poisoned,
}

pub struct Transfer<'a> {
    from: &'a Account,
    to: &'a Account,
    amount: u64,
}

impl<'a> Transfer<'a> {
    pub fn new(from: &'a Account, to: &'a Account, amount: u64) -> Result<Self, TransferError> {
        if from.id() == to.id() {
            return Err(TransferError::SameAccount);
        }
        Ok(Self { from, to, amount })
    }

    fn ordered_accounts(&self) -> [&Account; 2] {
        [self.from, self.to]
    }

    pub fn lock_plan(&self) -> [u32; 2] {
        self.ordered_accounts().map(Account::id)
    }

    pub fn commit(&self) -> Result<(), TransferError> {
        let [first, second] = self.ordered_accounts();
        let mut first_balance = try_balance(first)?;
        let mut second_balance = try_balance(second)?;
        let (debit, credit) = if first.id() == self.from.id() {
            (&mut *first_balance, &mut *second_balance)
        } else {
            (&mut *second_balance, &mut *first_balance)
        };

        *debit = debit
            .checked_sub(self.amount)
            .ok_or(TransferError::InsufficientFunds)?;
        *credit = credit
            .checked_add(self.amount)
            .ok_or(TransferError::BalanceOverflow)?;
        Ok(())
    }
}

fn try_balance(account: &Account) -> Result<MutexGuard<'_, u64>, TransferError> {
    account.cents.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => TransferError::Busy,
        TryLockError::Poisoned(_) => TransferError::Poisoned,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contention_is_bounded() {
        let left = Account::new(1, 10);
        let right = Account::new(2, 10);
        let guard = right.cents.lock().unwrap();
        assert_eq!(
            Transfer::new(&left, &right, 2).unwrap().commit(),
            Err(TransferError::Busy)
        );
        drop(guard);
        assert_eq!((left.balance(), right.balance()), (10, 10));
    }
}

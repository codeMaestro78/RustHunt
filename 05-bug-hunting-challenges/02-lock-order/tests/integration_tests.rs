use rf_lock_order::{Account, Transfer, TransferError};

#[test]
fn opposing_transfers() {
    let left = Account::new(2, 10);
    let right = Account::new(9, 10);
    let east = Transfer::new(&left, &right, 3).unwrap();
    let west = Transfer::new(&right, &left, 1).unwrap();
    assert_eq!(east.lock_plan(), [2, 9]);
    assert_eq!(west.lock_plan(), [2, 9]);
    east.commit().unwrap();
    west.commit().unwrap();
    assert_eq!((left.balance(), right.balance()), (8, 12));
}

#[test]
fn reversed_transfer_at_account_limit() {
    let source = Account::new(9, 20);
    let destination = Account::new(2, u64::MAX);
    assert_eq!(
        Transfer::new(&source, &destination, 1).unwrap().commit(),
        Err(TransferError::BalanceOverflow)
    );
    assert_eq!((source.balance(), destination.balance()), (20, u64::MAX));
}

#[test]
fn invalid_transfer() {
    let left = Account::new(2, 1);
    let right = Account::new(9, 7);
    assert!(matches!(
        Transfer::new(&left, &left, 1),
        Err(TransferError::SameAccount)
    ));
    assert_eq!(
        Transfer::new(&left, &right, 2).unwrap().commit(),
        Err(TransferError::InsufficientFunds)
    );
    assert_eq!((left.balance(), right.balance()), (1, 7));
}

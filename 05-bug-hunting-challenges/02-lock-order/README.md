# Incident lab · Contended ledger transfers

The ledger reports contention during opposite-direction transfers, and some rejected operations leave an unexpected balance.

## Expected behavior

Take locks in ascending account ID order regardless of transfer direction. Return Busy if either lock is held and preserve both balances on any rejection. A successful transfer subtracts and adds the same amount.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 95 minutes
- Intentional defects — 2
- Prerequisites — `beginner/05-expense-tracker`, `advanced/08-rate-limiting-service`
- Concepts — lock ordering, try_lock, bounded contention, all-or-nothing updates
- Debugging objective — Analyze opposing transfers and prove that a rejected transfer leaves both balances intact.

## Lab handoff

Sketch the wait-for cycle that blocking acquisition could create. Add a test that holds the lower-ID lock and verifies Busy leaves both balances unchanged when the lower ID is the destination.

## Known limitations

Account IDs identify distinct accounts. Attempts use nonblocking acquisition so the incident stays reproducible without a hung test. Balances are unsigned cents.

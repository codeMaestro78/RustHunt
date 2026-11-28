# Expense tracker

A receipt batch report reads signed amounts and produces totals by category.

## Expected behavior

Accept one category and one decimal amount per line, with an optional leading minus sign. One decimal digit denotes tenths of a currency unit, two digits denote cents, and no fraction means whole units. Negative amounts are refunds and reduce the category total. Use checked i64 cent totals and emit categories in sorted order.

## Run and test

From this directory:

```sh
cargo run -- fixtures/ledger.csv
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 50 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/02-primitive-data-types`, `fundamentals/12-collections`, `fundamentals/13-strings`, `fundamentals/14-error-handling`
- Concepts — decimal text, integer cents, signed totals, CSV fixture
- Debugging objective — Separate errors in money parsing from mistakes in aggregating complete records.

## Known limitations

Input is a simple comma-delimited format without headers, quotes, or currency symbols.

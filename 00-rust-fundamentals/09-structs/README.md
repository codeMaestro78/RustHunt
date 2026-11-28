# Library loan renewal

A library desk extends an existing book loan and records how many times it was renewed.

## Expected behavior

A successful renewal adds seven days to the current due day and consumes one of two allowed renewals. Further requests return false and preserve the loan state.

## Run and test

From this directory:

```sh
cargo check
cargo run
cargo test
```

The starter builds and has at least one failing behavior test. Use [the debugging journal](DEBUGGING_JOURNAL.md) to
record the evidence and add a regression for a case you investigated.

## Learning objectives

- Difficulty — Fundamentals
- Estimated time — 25 minutes
- Intentional bugs — 1
- Prerequisites — [variables and mutability](../01-variables-and-mutability/README.md), [functions](../03-functions/README.md)
- New concepts and practice — struct invariants, methods, mutable self
- Debugging objective and skill — Check the relationship between method return values and struct state after each call.

## Known limitations

The day is an integer within the supported calendar range. Reservations are outside the model.

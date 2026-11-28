# Locker pickup instructions

A collection terminal tells customers where to pick up an order, using the locker size and whether the order has an access code.

## Expected behavior

A large locker with a code uses the loading bay. A small locker with a code uses the lobby. An order without a code always goes to the service desk.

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
- Prerequisites — [control flow](../04-control-flow/README.md), [enums](../10-enums/README.md)
- New concepts and practice — tuple patterns, match guards, pattern ordering
- Debugging objective and skill — Read overlapping patterns and verify each row of a decision table.

## Known limitations

The code is represented by its presence. Code validation is handled elsewhere.

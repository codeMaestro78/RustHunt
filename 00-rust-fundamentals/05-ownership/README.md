# Outgoing parcel label

A dispatch tool produces both a parcel label and a shipment manifest entry from the recipient name.

## Expected behavior

Return the label `Ship to: <name>` and the manifest entry `Recipient: <name>` in that order. Preserve the recipient text.

## Run and test

From this directory:

```sh
cargo check
cargo run
cargo test
```

The starter stops at a compiler diagnostic. Run the tests again after it builds. Use [the debugging journal](DEBUGGING_JOURNAL.md) to
record the evidence and add a regression for a case you investigated.

## Learning objectives

- Difficulty — Fundamentals
- Estimated time — 25 minutes
- Intentional bugs — 1
- Prerequisites — [variables and mutability](../01-variables-and-mutability/README.md)
- New concepts and practice — String ownership, moves, borrowing at function boundaries
- Debugging objective and skill — Trace who owns an input after a function call and choose an appropriate function contract.

## Known limitations

Formatting is local and the caller supplies the recipient name.

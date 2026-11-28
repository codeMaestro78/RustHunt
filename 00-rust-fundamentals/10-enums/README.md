# Shipment tracking events

A shipment projection folds tracking events into the status shown to a customer.

## Expected behavior

A dispatch moves Packed to InTransit. A delivery moves InTransit to Delivered. Either event is ignored in any other state, and Delivered is terminal.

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
- Prerequisites — [control flow](../04-control-flow/README.md)
- New concepts and practice — enum variants, state transitions, exhaustive match
- Debugging objective and skill — Model legal transitions and catch a state regression using an event sequence.

## Known limitations

The model excludes returns and shipment cancellation.

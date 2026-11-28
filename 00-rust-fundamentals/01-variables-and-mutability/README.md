# Warehouse stock adjustment

A warehouse terminal replays signed stock adjustments against an opening count.

## Expected behavior

Apply adjustments in order and return the final count. Opening with 12 units and applying +5, −3, +2 produces 16. An empty adjustment list preserves the opening count.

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
- Estimated time — 15 minutes
- Intentional bugs — 1
- Prerequisites — Run a Cargo command and read a function signature.
- New concepts and practice — immutable bindings, mutable bindings, accumulation
- Debugging objective and skill — Trace a value across assignments and explain which binding needs to change.

## Known limitations

Inputs are trusted and arithmetic stays within the i32 range.

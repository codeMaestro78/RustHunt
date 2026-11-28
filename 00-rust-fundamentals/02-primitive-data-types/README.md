# Weather station readings

A weather station reports the mean of temperatures logged as whole degrees.

## Expected behavior

Average signed Celsius readings and retain fractional degrees. Return None for an empty sample. The average of −2, −1, and 0 is −1.0 °C.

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
- Estimated time — 20 minutes
- Intentional bugs — 1
- Prerequisites — Run a Cargo command and read a function signature.
- New concepts and practice — signed integers, floating-point division, numeric conversions
- Debugging objective and skill — Trace operand types through a calculation and explain where precision is lost.

## Known limitations

Readings use i16 and the caller supplies the full sample in memory.

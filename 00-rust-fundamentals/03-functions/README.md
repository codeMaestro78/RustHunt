# Room reservation quote

A guesthouse booking tool quotes room charges in cents and applies a fixed voucher.

## Expected behavior

Multiply the nightly rate by the nights, then subtract the voucher. Clamp the charge at zero when the voucher covers the room charge. Three nights at 4,500 cents with a 500-cent voucher cost 13,000 cents.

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
- Prerequisites — [primitive data types](../02-primitive-data-types/README.md)
- New concepts and practice — function signatures, arguments, return types
- Debugging objective and skill — Follow parameter units and return values across functions.

## Known limitations

Inputs are unsigned, and the nightly rate multiplied by nights fits in u32.

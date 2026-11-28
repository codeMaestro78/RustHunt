# Service port configuration

A service loader reads an optional port override from configuration text.

## Expected behavior

Missing input selects port 8080. A present value must parse as u16 and be greater than zero. Return Invalid for malformed or out-of-range text, and Zero for zero. Surrounding whitespace is accepted.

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
- Intentional bugs — 2
- Prerequisites — [primitive data types](../02-primitive-data-types/README.md), [enums](../10-enums/README.md)
- New concepts and practice — Option, Result, parse errors, validation
- Debugging objective and skill — Distinguish missing, malformed, and invalid values at a configuration boundary.

## Known limitations

This loader parses one setting and does not bind network sockets.

# Station display name

A rail station display prepares a short label from a station name.

## Expected behavior

Return a borrowed prefix of up to the requested number of Unicode scalar values. Keep all text when it fits. Support empty input and a zero limit.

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
- Estimated time — 30 minutes
- Intentional bugs — 1
- Prerequisites — [primitive data types](../02-primitive-data-types/README.md), [slices](../08-slices/README.md)
- New concepts and practice — UTF-8, byte boundaries, Unicode scalar values
- Debugging objective and skill — Reproduce a Unicode boundary panic and explain how character counts relate to byte offsets.

## Known limitations

The limit counts Unicode scalar values. Grapheme clusters and terminal display columns can have different widths.

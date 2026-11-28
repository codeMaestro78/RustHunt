# Telemetry window

An instrument dashboard displays a contiguous window of the most recent measurements.

## Expected behavior

Return a borrowed view of the last requested number of samples. An oversized request returns all available samples. A zero request returns an empty view.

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
- Prerequisites — [references](../07-references/README.md)
- New concepts and practice — borrowed slices, half-open ranges, checked indexing
- Debugging objective and skill — Use boundary examples to reason about valid ranges and empty slices.

## Known limitations

The caller provides the input samples in chronological order.

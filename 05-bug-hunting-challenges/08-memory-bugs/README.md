# Memory lab · Overlapping buffer compaction

A receive buffer relocates ranges and compacts unread data after a record is consumed.

## Expected behavior

Relocate a source range even when it overlaps the destination. Consuming a prefix leaves exactly the remaining bytes. Reject invalid ranges without mutating the buffer.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 105 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/06-borrowing`, `fundamentals/08-slices`, `expert/01-memory-pool`
- Concepts — raw pointer audit, overlapping copies, bounds, Miri
- Debugging objective — Prove the raw helper's safety invariants separately from the public compactor's correctness.

## Lab handoff

Explain the assertion, allocation, initialization and overlap guarantees for the unsafe block. Run `cargo +nightly miri test --lib --locked` after installing nightly Miri. Add a regression where the destination begins inside the source and touches the end of the buffer.

## Known limitations

The raw helper is isolated in raw.rs and checked against slice copy semantics. All public APIs are safe. The seeded defects are logical and keep memory accesses in bounds. Stable Rust builds the lab. The optional Miri audit requires nightly.

### Reproduce the memory audit

Run these commands from this directory. The dated nightly was used for the
raw helper's model-check tests across all valid ranges of the fixed sample.

```sh
rustup toolchain install nightly-2025-09-01 --profile minimal --component miri,rust-src
cargo +nightly-2025-09-01 miri test --locked --lib
```

The ordinary integration tests exercise the intentional logic defects.

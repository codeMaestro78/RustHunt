# Recoverable event projection

A service projects partitioned inventory events into account balances and stores checkpoints so consumers can recover from interrupted delivery. Multiple clients share a projection. Investigate its behavior across retries and failed batches.

## Expected behavior

Each partition starts at sequence 1 and has a separate checkpoint. New events must be contiguous for their partition; an already checkpointed event is ignored. A gap returns `SequenceGap` with the expected and actual sequences. Each accepted delta uses checked signed arithmetic. An overflow returns `ArithmeticOverflow`. A batch succeeds as one atomic state change, or leaves both balances and checkpoints unchanged. Clones of the projection share one synchronized state; snapshots represent a consistent point in time. Events within a batch are ordered as supplied.

## Run and test

From this directory run `cargo run`, `cargo check`, and `cargo test`. Inspect the integration tests and use the debugging journal for observations, root causes, and regression coverage. Run `cargo clippy` and `cargo fmt --check` when reviewing your changes.

## Learning objectives

- Difficulty: advanced; estimated time: 150 minutes; intentional defects: 3.
- Prerequisites: simple database, replica and quorum behavior, ownership and borrowing, and `Result`.
- Concepts: shared state, mutex ownership, ordered event streams, atomic updates, arithmetic failures, and idempotent delivery.
- Skills acquired: reason about invariants across partial failure, design reproducible edge cases, and review transaction boundaries.
- Debugging objectives: reconstruct state transitions before and after retries, gaps, and interrupted batches; add regression tests for your fixes.

## Known limitations

This is an in-memory simulator, not a durable event store. It models one process and assumes event sequences do not wrap. There is no network, persistence, schema migration, or production money-handling behavior. The fixture is a human-readable sample rather than an input format.

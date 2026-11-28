# Atomic SPSC ring queue

One producer and one consumer exchange u64 messages through a bounded preallocated ring without locks.

## Expected behavior

Expose exactly the requested positive capacity. A full push returns the original value, an empty pop returns None, and accepted messages arrive in FIFO order through repeated wraps. The handles may be moved to distinct threads.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Expert
- Estimated time — 150 minutes
- Intentional defects — 2
- Prerequisites — `advanced/06-message-broker`, `expert/04-mini-runtime`
- Concepts — acquire and release ordering, single-producer ownership, ring invariants, cache-line alignment
- Debugging objective — Prove which cursors publish space and data, then trace FIFO order across a wrap.

## Known limitations

Requires a target with 64-bit atomics. The ring stores integer messages, with one extra slot for distinguishing full and empty. Concurrency tests stage visits but do not constitute a formal memory-model proof.

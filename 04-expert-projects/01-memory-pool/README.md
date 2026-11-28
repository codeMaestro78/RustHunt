# Generational memory pool

A fixed-capacity slot pool holds reusable resources without requiring callers to retain references across mutations.

## Expected behavior

Each insertion uses one distinct vacant slot. A live handle can read or remove its value. Removal releases the slot for later reuse, and subsequent allocations must reject prior handles. Exhausted generations retire the slot.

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
- Estimated time — 105 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/06-borrowing`, `fundamentals/07-references`, `intermediate/05-in-memory-cache`
- Concepts — generational handles, slot reuse, free-list invariants, resource lifetime
- Debugging objective — Prove that simultaneous live allocations occupy distinct slots and that a reused slot rejects stale handles.

## Known limitations

Use a handle only with the pool that issued it. The pool uses safe Rust and models allocator invariants without raw memory.

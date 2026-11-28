# MVCC key-value database engine

An in-memory storage engine supports overlapping transactions over versioned records.

## Expected behavior

Read your transaction's own pending writes first, then the most recent revision visible at its start. Reject a write-set commit atomically if any touched key changed since the transaction started, including deletions. Disjoint writes can commit independently.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Advanced
- Estimated time — 120 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/12-collections`, `intermediate/08-simple-database`
- Concepts — snapshot versions, optimistic commits, tombstones, transaction write sets
- Debugging objective — Trace visibility and write conflicts through an interleaved transaction history.

## Known limitations

Transactions operate on the engine that created them. The engine has no disk pages, history compaction, or serializable read-set checks. Interleavings are staged by the caller.

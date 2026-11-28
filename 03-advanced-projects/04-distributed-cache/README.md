# Three-replica quorum cache simulator

Three local replicas store cache records, and the operator can toggle node availability.

## Expected behavior

A write succeeds with at least two reachable replicas and updates those replicas. On quorum rejection, change no replica value. Reads require two reachable replicas and choose the highest revision among reachable records. Reads of missing keys return None when a quorum is available.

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
- Estimated time — 110 minutes
- Intentional defects — 2
- Prerequisites — `intermediate/05-in-memory-cache`, `advanced/03-database-engine`
- Concepts — replica versions, quorum reads and writes, fault injection, partial state
- Debugging objective — Reproduce a partition and distinguish availability from the freshness of the returned value.

## Known limitations

Deterministic simulator with one coordinator and no network, automatic repair, or consensus algorithm. Revision gaps are permitted.

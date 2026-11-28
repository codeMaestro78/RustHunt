# TTL and LRU cache

A worker caches recently requested build metadata. Capacity and expiration are independent.

## Expected behavior

Return a value only before its expiration tick. Insertion and successful reads count as use. Discard expired entries before evicting the least-recently used live entry. An overwrite updates the value and expiration. A cache of capacity zero stores nothing.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Intermediate
- Estimated time — 65 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/06-borrowing`, `fundamentals/07-references`, `fundamentals/12-collections`, `beginner/03-todo-cli`
- Concepts — generic keys and values, borrowed access, expiration, LRU eviction
- Debugging objective — Trace both indexes across reads, expiry, refreshes, and replacements with an injected tick.

## Known limitations

Single-threaded cache with caller-supplied nondecreasing ticks. Recency tracking favors readability for small capacities.

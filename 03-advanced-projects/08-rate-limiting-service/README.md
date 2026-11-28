# Concurrent fixed-window rate limiter

A preview service limits admissions per client. Request setup can overlap between threads.

## Expected behavior

An admission consumes one unit of the active client window. Preflight can be dropped without spending quota. Commit checks and consumes quota against the current window as one operation, even when several callers prepared together. A new window opens when elapsed ticks reach the configured duration.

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
- Estimated time — 105 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/09-structs`, `fundamentals/12-collections`, `intermediate/05-in-memory-cache`
- Concepts — Mutex, read-modify-write, borrowed pending requests, barrier synchronization
- Debugging objective — Construct a schedule in which two callers observe one remaining admission before either commits.

## Known limitations

The caller supplies nondecreasing preflight ticks per client. Preparing a request advances the window when due. Finishing a pending request uses the active window at finish time. There is no background pruning or network service.

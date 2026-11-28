# Deterministic task scheduler

A dispatch tool schedules jobs by deadline and resolves jobs that share a deadline by priority.

## Expected behavior

Dispatch only jobs whose deadline has arrived. Choose the earliest deadline, then the highest priority, then the oldest submission. Canceled jobs never run and cannot hide other due work. A cancellation reports whether the job was active.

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
- Prerequisites — `fundamentals/10-enums`, `fundamentals/12-collections`, `beginner/01-calculator`
- Concepts — BinaryHeap, tuple ordering, stable ties, lazy cancellation
- Debugging objective — Explain the difference between a canceled heap entry, an empty queue, and a queue with only future work.

## Known limitations

A tick comes from the caller. This in-memory scheduler uses a u64 sequence and expects fewer than u64::MAX submissions.

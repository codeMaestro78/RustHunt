# Manual future executor

A single-threaded executor drives pinned futures in explicit ticks, with a thread-safe wake signal for each task.

## Expected behavior

Poll a newly spawned task on its first tick and a pending task only after a wake. Either wake method must schedule a poll. A wake during a poll must leave the task ready for a subsequent tick. Drop completed tasks and report the pending count.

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
- Estimated time — 120 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/07-references`, `advanced/02-async-job-queue`
- Concepts — Future::poll, Pin, Waker, Arc, atomic readiness
- Debugging objective — Trace the readiness transitions when a future wakes itself while polling and when an external handle wakes it later.

## Known limitations

No I/O reactor, timers, blocking run loop, or unsafe code. The caller drives ticks.

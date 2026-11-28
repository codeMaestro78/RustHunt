# Bounded Tokio job queue

Clients submit data-processing jobs to an async worker and receive an independent completion handle.

## Expected behavior

Nonblocking submissions distinguish full from closed and return the original job on either rejection. Async submissions wait for room or report closure. The worker squares each accepted input and drains accepted work after all clients drop. Dropping one reply receiver leaves other jobs eligible for processing.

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
- Estimated time — 90 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/14-error-handling`, `intermediate/07-task-scheduler`
- Concepts — Tokio mpsc, oneshot replies, backpressure, async cancellation, graceful drain
- Debugging objective — Prove queue capacity and receiver cancellation behavior with staged inputs and no sleeps.

## Known limitations

One worker task, no retries, and a capacity within Tokio's supported limits. The input is a u32 and the result is a u64.

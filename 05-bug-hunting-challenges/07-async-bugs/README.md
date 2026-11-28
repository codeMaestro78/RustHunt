# Async lab · Canceled frame reads

A telemetry spool receives each record as a header chunk followed by a data chunk.

## Expected behavior

Return one complete frame per read. Dropping a pending read must leave enough state for the next read to finish that frame. Closing before any header is clean EOF. Closing between header and data is truncation. Reject chunks arriving in the wrong order.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 120 minutes
- Intentional defects — 2
- Prerequisites — `advanced/02-async-job-queue`, `expert/04-mini-runtime`, `bug-hunting/01-fragmented-frames`
- Concepts — cancellation safety, manual polling, async mpsc, persistent state machines
- Debugging objective — Pin and poll a receive future to its suspension point and trace what remains after dropping it.

## Lab handoff

Create a diagram for the receive states. Add a test that cancels twice between the same header and payload, then verifies a second complete frame still arrives in order.

## Known limitations

In-process typed chunks. A malformed chunk is consumed. The demo closes the channel mid-frame.

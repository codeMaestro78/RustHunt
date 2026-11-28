# Performance lab · Telemetry report allocation budget

A telemetry report gives correct summaries for samples, then falls behind as the number of distinct service tags increases.

## Expected behavior

Normalize service names with trim and ASCII lowercase, count records per service, preserve order of first appearance, and expose each group's last message as a borrowed view. Track group lookup attempts and copied message bytes. For N unique tags, use at most 2N logical lookup attempts and copy zero message bytes.

## Run and test

From this directory:

```sh
cargo run --release -- 128
cargo run --release -- 256
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 105 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/07-references`, `fundamentals/12-collections`, `fundamentals/13-strings`, `expert/01-memory-pool`
- Concepts — Cow, borrowed payloads, operation counters, high-cardinality workloads
- Debugging objective — Measure lookup work and copied bytes independently while preserving output order and values.

## Lab handoff

Record the counters for both sample sizes before changing the code. Repeat after the fix and add a workload that alternates repeated tags and new tags. Check the counters alongside first-seen order and the last payload.

## Known limitations

This models work with counters and checks the payload representation. It does not measure process memory or elapsed time. Lines without a separator are skipped.

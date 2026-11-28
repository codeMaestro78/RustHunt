# Student roster and grade manager

A registrar manages student records and computes grade averages.

## Expected behavior

Enroll unique numeric IDs with nonempty names. A failed enrollment leaves existing state unchanged. Record scores 0 through 100 for known IDs. An ungraded record has no average. Fractional averages retain precision.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 45 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/02-primitive-data-types`, `fundamentals/09-structs`, `fundamentals/12-collections`, `fundamentals/14-error-handling`
- Concepts — record identity, map entries, mutation and errors, numeric aggregation
- Debugging objective — Check the state after a rejected write and preserve precision in aggregate results.

## Known limitations

In-memory roster with no grading weights or persistence.

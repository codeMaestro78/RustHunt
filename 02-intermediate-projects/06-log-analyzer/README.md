# Borrowed incident log analyzer

A responder summarizes errors by service from a captured log.

## Expected behavior

Read tick, level, service, and message separated by pipes. Include ERROR rows at or after the supplied tick. Report count and latest tick/message per service, keeping the first message on equal ticks. Reject invalid records with their one-based line number.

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
- Prerequisites — `fundamentals/07-references`, `fundamentals/12-collections`, `fundamentals/14-error-handling`, `beginner/04-word-counter`
- Concepts — borrowed records, timestamp filtering, ordered maps, aggregate invariants
- Debugging objective — Follow unsorted events through an inclusive time window and grouped summary.

## Known limitations

Plain UTF-8 capture with integer ticks. Message text may contain additional pipes. Output borrows from the capture.

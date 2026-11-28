# Journaled key-value database

A deployment tool stores key changes in an append-only JSON Lines journal. Each line is a batch of changes.

## Expected behavior

Replaying a journal must reproduce successful sets and deletes in their original order. When writing a batch returns an error, live values must remain as they were before the operation. Reject malformed journal records.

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
- Estimated time — 85 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/14-error-handling`, `fundamentals/15-modules`, `beginner/03-todo-cli`
- Concepts — serialization, BufRead and Write, error injection, replay, transaction boundaries
- Debugging objective — Compare committed state with recovered state and inject a writer failure at the commit boundary.

## Known limitations

Single writer, supplied by the caller. A successful write means the supplied writer accepted the bytes. Flush, fsync, and recovery from a partially written record are outside this exercise.

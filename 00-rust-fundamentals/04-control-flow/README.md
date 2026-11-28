# Support ticket routing

A support desk routes tickets by pending time and customer priority.

## Expected behavior

A blocked customer goes to Escalations immediately. Otherwise a ticket aged at least 60 minutes goes to Follow-up. Younger tickets go to Intake.

## Run and test

From this directory:

```sh
cargo check
cargo run
cargo test
```

The starter builds and has at least one failing behavior test. Use [the debugging journal](DEBUGGING_JOURNAL.md) to
record the evidence and add a regression for a case you investigated.

## Learning objectives

- Difficulty — Fundamentals
- Estimated time — 20 minutes
- Intentional bugs — 2
- Prerequisites — Run a Cargo command and read a function signature.
- New concepts and practice — if and else, boolean conditions, boundary values
- Debugging objective and skill — Build a decision table and confirm which branch wins for overlapping conditions.

## Known limitations

The elapsed minutes and blocked flag are supplied by the caller.

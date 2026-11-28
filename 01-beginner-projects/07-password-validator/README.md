# Sample password policy validator

A registration form prototype presents all rule violations at once.

## Expected behavior

Check at least eight Unicode scalar values, at least one ASCII letter, at least one ASCII digit, and no Unicode whitespace. Return every violation in that order. The demo uses sample strings.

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
- Estimated time — 35 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/04-control-flow`, `fundamentals/11-pattern-matching`, `fundamentals/13-strings`
- Concepts — Unicode scalar counts, ASCII predicates, aggregating validation issues
- Debugging objective — Distinguish the units of the length and digit requirements.

## Known limitations

Training policy only. It does not implement account security, password storage, or strength estimation.

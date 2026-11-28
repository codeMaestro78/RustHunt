# Recursive JSON configuration parser

A configuration loader parses one JSON document. Its own descent handles arrays and objects, and serde_json decodes individual number, string, and literal tokens.

## Expected behavior

Parse one JSON value with optional surrounding JSON whitespace. A remaining token after that value is a trailing-input error. For repeated keys the last value wins. Reject malformed syntax and containers nested beyond 32 levels.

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
- Estimated time — 80 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/08-slices`, `fundamentals/11-pattern-matching`, `fundamentals/13-strings`, `fundamentals/14-error-handling`, `beginner/08-student-record-manager`
- Concepts — recursive descent, input cursors, map policies, scalar decoding
- Debugging objective — Investigate document boundaries and duplicate object key handling.

## Known limitations

Errors identify the category. Numeric representation uses serde_json's default number type.

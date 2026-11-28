# Incident subject preview

An incident dashboard displays a subject preview borrowed from an incoming message.

## Expected behavior

Return the text before the first newline, trimming whitespace from both ends. Return the empty string when the first line is blank or the input is empty.

## Run and test

From this directory:

```sh
cargo check
cargo run
cargo test
```

The starter stops at a compiler diagnostic. Run the tests again after it builds. Use [the debugging journal](DEBUGGING_JOURNAL.md) to
record the evidence and add a regression for a case you investigated.

## Learning objectives

- Difficulty — Fundamentals
- Estimated time — 30 minutes
- Intentional bugs — 1
- Prerequisites — [ownership](../05-ownership/README.md)
- New concepts and practice — references as return values, reference provenance, lifetime elision
- Debugging objective and skill — Explain what keeps a returned reference alive and where the referenced data resides.

## Known limitations

The preview is plain text and does not rewrite the input.

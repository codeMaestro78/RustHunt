# Dispatch file excerpt reader

An operator extracts a line range from a dispatch log.

## Expected behavior

Return the inclusive, one-based line range that exists in a UTF-8 file. EOF can shorten the excerpt. Reject zero or reversed ranges. Surface open and read errors encountered before the end of the requested range.

## Run and test

From this directory:

```sh
cargo run -- fixtures/dispatch.txt 2 3
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 40 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/04-control-flow`, `fundamentals/13-strings`, `fundamentals/14-error-handling`
- Concepts — buffered file reads, iterators of Result, one-based indexing
- Debugging objective — Follow line numbering and input errors from a reader through the CLI.

## Known limitations

The CLI reads one text file and displays the excerpt without adding line numbers.

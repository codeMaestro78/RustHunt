# Todo list manager

A command-line task list loads a tab-separated snapshot, then lists records, adds a task, or completes a task by ID.

## Expected behavior

Each line contains a positive ID, a completion flag (0 or 1), and a title. Preserve IDs, titles, state, and row order when loading and saving. New tasks get the next ID after the highest existing ID, or ID 1 for an empty list. Reject duplicate IDs and malformed rows.

## Run and test

From this directory:

```sh
cargo run -- fixtures/archive.tsv list
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 45 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/06-borrowing`, `fundamentals/12-collections`, `fundamentals/14-error-handling`, `fundamentals/15-modules`
- Concepts — file I/O, record decoding, identity, mutable collections
- Debugging objective — Follow a saved task through loading, editing, and serialization. Explain which invariants must survive reload.

## Known limitations

Single-user snapshots. Writes replace the file, so do experiments on a copy of the fixture. Titles cannot include tabs or line breaks.

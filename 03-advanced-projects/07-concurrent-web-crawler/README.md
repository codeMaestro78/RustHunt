# Concurrent crawler over a fixture site

A documentation crawler fetches link graphs from a local source through an async trait.

## Expected behavior

Visit the seed at depth zero. Attempt each page at most once, including missing pages, and visit nothing below the maximum depth. Limit simultaneous fetches to the specified parallelism. Report visits ordered by depth then name.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Advanced
- Estimated time — 115 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/12-collections`, `advanced/02-async-job-queue`, `intermediate/07-task-scheduler`
- Concepts — JoinSet, bounded parallelism, async fetch traits, frontier deduplication
- Debugging objective — Track discovered, scheduled, and finished pages separately as workers traverse an overlapping graph.

## Known limitations

Fixture pages provide the same async boundary as a fetcher without live web traffic or HTML parsing. No retries or indexing.

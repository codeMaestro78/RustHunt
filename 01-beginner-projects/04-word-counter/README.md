# Newsletter word counter

A newsletter editor checks repeated words in UTF-8 drafts.

## Expected behavior

Split on whitespace, trim nonalphabetic characters from each end, ignore empty fields, and lowercase using Unicode. Rank by decreasing count, with lexicographically ascending words for ties.

## Run and test

From this directory:

```sh
cargo run -- fixtures/newsletter.txt
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 40 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/12-collections`, `fundamentals/13-strings`, `fundamentals/14-error-handling`
- Concepts — UTF-8 text, iterators, frequency maps, comparator ties
- Debugging objective — Trace normalization separately from ranking and test mixed-case text.

## Known limitations

Internal punctuation stays in a field. Unicode normalization and locale-specific collation are outside this exercise.

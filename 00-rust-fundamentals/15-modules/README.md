# Shipping receipt modules

A small shipping crate turns package weights into printable receipts.

## Expected behavior

Quote 450 cents up to and including 1,000 grams. Quote 750 cents above that limit. Expose receipts through the public library entry point.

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
- Estimated time — 25 minutes
- Intentional bugs — 1
- Prerequisites — [functions](../03-functions/README.md), [structs](../09-structs/README.md)
- New concepts and practice — module paths, item visibility, public API design
- Debugging objective and skill — Follow the call across sibling modules and audit the API boundary.

## Known limitations

Only one destination zone is covered. The caller validates package weights.

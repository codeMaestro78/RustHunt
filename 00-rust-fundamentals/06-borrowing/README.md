# Packing list update

A packing desk remembers the first item on a list while appending the next item.

## Expected behavior

Append the supplied item and return a copy of the item that was first before the update. When the list starts empty, append the item and return None.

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
- Prerequisites — [ownership](../05-ownership/README.md)
- New concepts and practice — shared borrowing, exclusive borrowing, borrow duration
- Debugging objective and skill — Identify how long a shared borrow is used across a collection mutation.

## Known limitations

The packing list holds item names in memory and permits duplicates.

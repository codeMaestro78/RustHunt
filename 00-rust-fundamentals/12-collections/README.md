# Parts count reconciliation

A repair shop reconciles several incoming shipments into a count per part number.

## Expected behavior

Return the summed quantity for every part number seen in the records. Iterate part numbers in sorted order. An empty report produces an empty map.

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
- Estimated time — 25 minutes
- Intentional bugs — 1
- Prerequisites — [variables and mutability](../01-variables-and-mutability/README.md), [borrowing](../06-borrowing/README.md)
- New concepts and practice — BTreeMap, entry updates, grouping repeated keys
- Debugging objective and skill — Trace a collection update for new and existing keys.

## Known limitations

Counts fit in u32. Part numbers are case-sensitive and assumed validated.

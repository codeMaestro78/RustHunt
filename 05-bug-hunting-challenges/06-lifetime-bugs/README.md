# Lifetime lab · Borrowed metadata lookup

A logging adapter queries metadata without allocating or copying a value.

## Expected behavior

Look up a key in semicolon-separated key=value fields. Trim keys and values, skip malformed or empty-key fields, and choose the first match. A returned value borrows from the line and may outlive the lookup key.

## Run and test

From this directory:

```sh
cargo check
cargo run
cargo test
```

The starter reports a compiler diagnostic. Run the behavior tests after it builds. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 70 minutes
- Intentional defects — 1
- Prerequisites — `fundamentals/07-references`, `fundamentals/08-slices`, `intermediate/06-log-analyzer`
- Concepts — lifetime elision, borrow provenance, borrowed return values, scope tests
- Debugging objective — Describe which input owns the returned field and show that the lookup key can expire first.

## Lab handoff

Draw both input scopes and one successful return scope. Add a regression that looks up two short-lived keys against the same record and retains both returned values.

## Known limitations

One borrowed record. The field syntax provides no escapes or case folding.

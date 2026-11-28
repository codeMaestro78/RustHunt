# Compiler lab · Pluggable diagnostics sink

A release auditor renders a sequence of checks into interchangeable text sinks.

## Expected behavior

Write one line per check with PASS or FAIL, a space, the supplied name, and a newline. Preserve order and propagate the sink's first formatting error. An empty list writes nothing.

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
- Estimated time — 60 minutes
- Intentional defects — 1
- Prerequisites — `fundamentals/14-error-handling`, `fundamentals/15-modules`, `intermediate/08-simple-database`
- Concepts — traits, generic bounds, formatting adapters, error propagation
- Debugging objective — Explain what operation the formatter asks its generic sink to support.

## Lab handoff

Record the primary diagnostic and explain why changing a concrete caller cannot supply a missing guarantee for all callers. Add a regression using a custom sink that accepts the first row and rejects the second.

## Known limitations

This reporter targets std::fmt text output. Report names are trusted strings.

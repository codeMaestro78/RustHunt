# Incident lab · Fragmented telemetry frames

A sensor gateway reports missing readings after a driver update changed how bytes are batched.

## Expected behavior

Read frames with a two-byte big-endian length (1 to 256) followed by the payload. Emit every complete frame in stream order, preserve partial prefixes across chunks, and reset the buffer on an invalid length. An ingest call that reports an error returns no frames for that call.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Bug Hunting
- Estimated time — 75 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/08-slices`, `fundamentals/13-strings`, `intermediate/08-simple-database`
- Concepts — binary framing, incremental parsing, buffer lifetime, boundary enumeration
- Debugging objective — Minimize a fragmented capture and explain how a decoder distinguishes incomplete and invalid input.

## Lab handoff

Draw the buffer contents after each chunk of the fixture. Add a regression for a chunk containing a complete frame followed by half the next header.

## Known limitations

An in-memory incident simulation. There is no network interface, resynchronization protocol, or end-of-stream operation.

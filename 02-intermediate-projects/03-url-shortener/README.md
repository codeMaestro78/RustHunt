# Expiring short-link registry

A local registry assigns short codes for links in a documentation index.

## Expected behavior

Register a simple HTTPS URL and return a base-36 code. Reuse an existing live code for the identical URL without refreshing its lifetime. Expiration is the first unavailable tick, and registering an expired destination allocates a new code.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Intermediate
- Estimated time — 65 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/12-collections`, `fundamentals/14-error-handling`, `beginner/03-todo-cli`, `intermediate/05-in-memory-cache`
- Concepts — base-36 identifiers, borrowed lookups, idempotency, expiry boundaries
- Debugging objective — Distinguish the lifetime of a destination string from that of its current code.

## Known limitations

Ticks are nondecreasing. URLs have an ASCII hostname and optional slash-prefixed suffix. The registry performs no network requests, redirect handling, or cleanup sweep.

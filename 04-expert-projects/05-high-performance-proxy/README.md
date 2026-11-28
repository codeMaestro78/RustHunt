# Shared-buffer reverse proxy core

A reverse proxy dispatches path-based requests to logical upstreams through an injectable transport.

## Expected behavior

Choose the longest matching path prefix on a segment boundary, regardless of configuration order. Ignore the query for matching and preserve the full target for forwarding. Preserve payload bytes by sharing the incoming Arc allocation. Report missing routes and upstream errors separately.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Expert
- Estimated time — 135 minutes
- Intentional defects — 2
- Prerequisites — `intermediate/04-http-client`, `advanced/01-multithreaded-server`, `bug-hunting/03-allocation-budget`
- Concepts — segment-aware routes, transport traits, Arc-backed zero-copy bodies, copy verification
- Debugging objective — Preserve routing specificity while checking that forwarding shares the original allocation.

## Known limitations

In-process proxy core with a recording transport. It models routing and buffer ownership without opening sockets, rewriting headers, TLS, or measuring throughput.

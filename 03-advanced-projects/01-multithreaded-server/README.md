# Multithreaded loopback HTTP server

A fixed set of workers handles status requests through an in-process dispatcher or a loopback TCP socket.

## Expected behavior

Handle GET and HEAD for /health and /version, returning 404 for unknown paths. HEAD omits the body and reports the GET representation length. Closing the server drains accepted jobs and returns the total number successfully served across all workers.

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
- Estimated time — 105 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/14-error-handling`, `intermediate/04-http-client`, `advanced/06-message-broker`
- Concepts — worker threads, bounded dispatch, joining workers, HTTP response metadata
- Debugging objective — Trace request data and aggregate worker reports at a clean shutdown.

## Known limitations

The default demo sends internal requests. Pass --listen-once to bind an ephemeral loopback port and serve one request. Single-message HTTP/1.1 training subset with fixed routes, finite worker queues, read/write deadlines, and no request bodies or keep-alive.

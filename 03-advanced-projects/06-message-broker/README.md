# Bounded topic message broker

An in-process broker fans out shared event text to bounded subscriber queues by topic.

## Expected behavior

A publish tries each current subscriber once. Count delivered, full, and disconnected subscribers separately. A full subscriber misses that event and stays subscribed. Remove disconnected subscribers. Subscribers on the same topic that accept all events see them in the same order.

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
- Estimated time — 90 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/06-borrowing`, `fundamentals/12-collections`, `advanced/02-async-job-queue`
- Concepts — Arc, Mutex, bounded sync channels, fan-out, nonblocking backpressure
- Debugging objective — Trace both delivery results and subscriber membership with multiple publishers and a slow consumer.

## Known limitations

Volatile in-process delivery without replay, retries, or network transport. A publish reports topic-local counts.

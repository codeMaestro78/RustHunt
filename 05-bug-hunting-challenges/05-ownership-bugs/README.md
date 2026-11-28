# Ownership lab · Queue handoff and receipt

A file-indexing sender moves an envelope to a worker and returns a receipt to its caller.

## Expected behavior

A successful send transfers the original payload allocation and returns its message ID and byte count. A failed send returns the original envelope. Empty payloads are accepted.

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
- Estimated time — 65 minutes
- Intentional defects — 1
- Prerequisites — `fundamentals/05-ownership`, `fundamentals/06-borrowing`, `advanced/06-message-broker`
- Concepts — single ownership, send errors, borrowing before transfer, allocation identity
- Debugging objective — Explain which data moves through the queue and which metadata the sender can retain.

## Lab handoff

Draw the success and failure ownership paths. Add a test that sends two differently sized payloads and checks both receipts and FIFO order.

## Known limitations

The sender uses a standard unbounded channel for this ownership exercise. It does not wait for a worker acknowledgment.

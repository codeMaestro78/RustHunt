# Fenced worker lease registry

A coordinator assigns exclusive, short-lived resource leases to workers. Each lease has a fencing token that distinguishes it from previous owners. Investigate the coordinator with a controlled clock and reproduce boundary, retry, and handoff scenarios.

## Expected behavior

`acquire` returns a unique increasing token and a deadline of current time plus a nonzero duration. A lease is active while `now < deadline`; a new owner may acquire the resource at the deadline. If the deadline cannot be represented, return `DeadlineOverflow` and leave state unchanged. `release` succeeds only for the most recently assigned token still stored for the resource, including an expired lease that has not yet been replaced; otherwise it returns `Stale` and leaves the current owner unchanged. `current` returns only an unexpired lease. Clones share synchronized state. Time readings used by a call are consistent within that call. Tests assume tokens do not overflow and the manual clock moves forward.

## Run and test

Use `cargo run`, `cargo check`, and `cargo test` in this directory. Record the initial symptoms and your reasoning in the debugging journal. Add regression tests and review with `cargo clippy` and `cargo fmt --check`.

## Learning objectives

- Difficulty: advanced; expected time: 150 minutes; intentional defects: 3.
- Prerequisites: async queues, shared ownership, ordered event projection, `Result`.
- New concepts: clock injection through a trait, fencing, lease boundaries, checked deadlines.
- Skills: deterministic testing of expiry and handoff, preventing stale ownership changes, reasoning under shared state.
- Debugging objectives: examine exact boundary behavior, reproduce a delayed owner, and compare state before and after a failed acquisition.

## Known limitations

The registry is in memory and does not coordinate across processes. Tokens are not persisted across restarts. The caller must enforce fencing tokens at the protected resource; this sample does not implement such a resource. The clock represents logical ticks rather than wall time.

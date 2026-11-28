# Rust concepts map

Use `rustforge start ID` to see the objective for a particular exercise.
The short identifiers below work anywhere inside RustForge.

| Concept | Fundamentals practice |
| --- | --- |
| Immutable and mutable bindings | `01-variables-and-mutability` |
| Signed integers and numeric conversion | `02-primitive-data-types` |
| Functions, arguments, and returns | `03-functions` |
| Conditional precedence and cutoff boundaries | `04-control-flow` |
| Ownership and moves | `05-ownership` |
| Shared and exclusive borrowing | `06-borrowing` |
| Returning borrowed views and lifetime elision | `07-references` |
| Slice ranges and edge cases | `08-slices` |
| Struct methods and invariants | `09-structs` |
| Enum-driven state transitions | `10-enums` |
| Tuple patterns and match ordering | `11-pattern-matching` |
| Ordered maps and repeated-key updates | `12-collections` |
| UTF-8, Unicode scalar values, and string slices | `13-strings` |
| `Option`, `Result`, and validation | `14-error-handling` |
| Module paths, visibility, and re-exports | `15-modules` |

See the [roadmap](learning-roadmap.md) for the preparation recommended for
each challenge.

## Applied practice

| Concept | Project or lab |
| --- | --- |
| Checked arithmetic, rounding and physical bounds | CLI calculator, Temperature converter, Expense tracker |
| Identity, snapshots, and rejected writes | Todo list manager, Student roster, Journaled database |
| Unicode, byte boundaries, and ordering | Word counter, Sample password policy validator, Log analyzer |
| Buffered I/O and short reads | File excerpt reader, HTTP client, Fragmented telemetry frames |
| Recursive descent and token boundaries | JSON parser, Pipeline mini shell |
| Generic containers, borrowed reads, and coordinated indexes | TTL/LRU cache, Short-link registry |
| Heap ordering and lazy cancellation | Task scheduler |
| Generic trait bounds and sink errors | Pluggable diagnostics sink |
| Move semantics and allocation identity | Queue handoff and receipt |
| Lifetime elision and borrow provenance | Borrowed metadata lookup, Log analyzer |
| Replay, snapshot isolation, and write conflicts | Journaled database, MVCC engine |
| Versions, quorum and fault injection | Three-replica cache simulator |
| Worker threads and bounded dispatch | Multithreaded HTTP server |
| Bounded channels, cancellation, and backpressure | Tokio job queue, Topic broker, Canceled frame reads |
| Barriers, shared state and lock ordering | Concurrent rate limiter, Contended ledger transfers |
| Snapshot comparisons and file fingerprints | File system watcher |
| Async fetch traits and deduplication | Concurrent fixture crawler |
| Generational handles and slot reuse | Generational memory pool |
| Alignment, free-range coalescing and bounds | Byte arena allocator |
| Raw pointer invariants and overlapping copies | Buffer compaction memory lab |
| Pinning, wakers, and atomic readiness | Manual future executor |
| Acquire/release ordering and ring cursors | Atomic SPSC ring queue |
| Borrowed payloads and algorithmic work counts | Telemetry allocation budget |
| Routing specificity and allocation identity | Shared-buffer proxy core |

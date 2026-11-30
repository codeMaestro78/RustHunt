# Learning roadmap

## Level 0 · Fundamentals

The numbered directories provide a reading order. Only the prerequisites in
the table are recommended preparation for each exercise. RustForge uses the
same dependency map to recommend an exercise with `next`.

| Challenge | Recommended prerequisites | Time |
| --- | --- | ---: |
| [01 · Warehouse stock adjustment](../00-rust-fundamentals/01-variables-and-mutability/README.md) | Basic Cargo use | 15 min |
| [02 · Weather station readings](../00-rust-fundamentals/02-primitive-data-types/README.md) | Basic Cargo use | 20 min |
| [03 · Room reservation quote](../00-rust-fundamentals/03-functions/README.md) | 02 | 20 min |
| [04 · Support ticket routing](../00-rust-fundamentals/04-control-flow/README.md) | Basic Cargo use | 20 min |
| [05 · Outgoing parcel label](../00-rust-fundamentals/05-ownership/README.md) | 01 | 25 min |
| [06 · Packing list update](../00-rust-fundamentals/06-borrowing/README.md) | 05 | 25 min |
| [07 · Incident subject preview](../00-rust-fundamentals/07-references/README.md) | 05 | 30 min |
| [08 · Telemetry window](../00-rust-fundamentals/08-slices/README.md) | 07 | 25 min |
| [09 · Library loan renewal](../00-rust-fundamentals/09-structs/README.md) | 01, 03 | 25 min |
| [10 · Shipment tracking events](../00-rust-fundamentals/10-enums/README.md) | 04 | 25 min |
| [11 · Locker pickup instructions](../00-rust-fundamentals/11-pattern-matching/README.md) | 04, 10 | 25 min |
| [12 · Parts count reconciliation](../00-rust-fundamentals/12-collections/README.md) | 01, 06 | 25 min |
| [13 · Station display name](../00-rust-fundamentals/13-strings/README.md) | 02, 08 | 30 min |
| [14 · Service port configuration](../00-rust-fundamentals/14-error-handling/README.md) | 02, 10 | 25 min |
| [15 · Shipping receipt modules](../00-rust-fundamentals/15-modules/README.md) | 03, 09 | 25 min |

After Level 0, you should be able to explain a compiler diagnostic using a
specific borrow or binding and reproduce a logic failure with a focused test.

## Level 1 · Beginner projects

| Project | Recommended preparation | Estimate |
| --- | --- | ---: |
| [CLI calculator](../01-beginner-projects/01-calculator/README.md) | 02, 03, 14 | 35 min |
| [Weather station temperature converter](../01-beginner-projects/02-temperature-converter/README.md) | 02, 03, 04, 14 | 35 min |
| [Todo list manager](../01-beginner-projects/03-todo-cli/README.md) | 06, 12, 14, 15 | 45 min |
| [Newsletter word counter](../01-beginner-projects/04-word-counter/README.md) | 12, 13, 14 | 40 min |
| [Expense tracker](../01-beginner-projects/05-expense-tracker/README.md) | 02, 12, 13, 14 | 50 min |
| [Dispatch file excerpt reader](../01-beginner-projects/06-file-reader/README.md) | 04, 13, 14 | 40 min |
| [Sample password policy validator](../01-beginner-projects/07-password-validator/README.md) | 04, 11, 13 | 35 min |
| [Student roster and grade manager](../01-beginner-projects/08-student-record-manager/README.md) | 02, 09, 12, 14 | 45 min |

## Level 2 · Intermediate projects

| Project | Recommended preparation | Estimate |
| --- | --- | ---: |
| [Recursive JSON configuration parser](../02-intermediate-projects/01-json-parser/README.md) | 08, 11, 13, 14, Student roster | 80 min |
| [Pipeline mini shell](../02-intermediate-projects/02-mini-shell/README.md) | 13, 15, Calculator | 75 min |
| [Expiring short-link registry](../02-intermediate-projects/03-url-shortener/README.md) | 12, 14, Todo, TTL cache | 65 min |
| [Loopback HTTP response client](../02-intermediate-projects/04-http-client/README.md) | 08, 13, 14, File reader | 85 min |
| [TTL and LRU cache](../02-intermediate-projects/05-in-memory-cache/README.md) | 06, 07, 12, Todo | 65 min |
| [Borrowed incident log analyzer](../02-intermediate-projects/06-log-analyzer/README.md) | 07, 12, 14, Word counter | 65 min |
| [Deterministic task scheduler](../02-intermediate-projects/07-task-scheduler/README.md) | 10, 12, Calculator | 65 min |
| [Journaled key-value database](../02-intermediate-projects/08-simple-database/README.md) | 14, 15, Todo | 85 min |

## Level 3 · Advanced projects

| Project | Recommended preparation | Estimate |
| --- | --- | ---: |
| [Multithreaded loopback HTTP server](../03-advanced-projects/01-multithreaded-server/README.md) | 14, HTTP client, Message broker | 105 min |
| [Bounded Tokio job queue](../03-advanced-projects/02-async-job-queue/README.md) | 14, Task scheduler | 90 min |
| [MVCC key-value database engine](../03-advanced-projects/03-database-engine/README.md) | 12, Journaled database | 120 min |
| [Three-replica quorum cache simulator](../03-advanced-projects/04-distributed-cache/README.md) | TTL cache, MVCC engine | 110 min |
| [Snapshot file system watcher](../03-advanced-projects/05-file-system-watcher/README.md) | 12, File reader, TTL cache | 90 min |
| [Bounded topic message broker](../03-advanced-projects/06-message-broker/README.md) | 06, 12, Job queue | 90 min |
| [Concurrent crawler over a fixture site](../03-advanced-projects/07-concurrent-web-crawler/README.md) | 12, Job queue, Task scheduler | 115 min |
| [Concurrent fixed-window rate limiter](../03-advanced-projects/08-rate-limiting-service/README.md) | 09, 12, TTL cache | 105 min |
| [Recoverable event projection](../03-advanced-projects/09-event-projection/README.md) | Journaled database, Quorum cache | 150 min |
| [Fenced worker lease registry](../03-advanced-projects/10-lease-registry/README.md) | Job queue, Event projection | 150 min |

## Level 4 · Expert projects

| Project | Recommended preparation | Estimate |
| --- | --- | ---: |
| [Generational memory pool](../04-expert-projects/01-memory-pool/README.md) | 06, 07, TTL cache | 105 min |
| [Layout-aware byte arena allocator](../04-expert-projects/02-custom-allocator/README.md) | 08, Memory pool, Memory audit lab | 145 min |
| [Atomic SPSC ring queue](../04-expert-projects/03-lock-free-queue/README.md) | Message broker, Future executor | 150 min |
| [Manual future executor](../04-expert-projects/04-mini-runtime/README.md) | 07, Job queue | 120 min |
| [Shared-buffer reverse proxy core](../04-expert-projects/05-high-performance-proxy/README.md) | HTTP client, Threaded server, Allocation lab | 135 min |

## Incident and debugging labs

| Lab | Recommended preparation | Handoff | Estimate |
| --- | --- | --- | ---: |
| [Incident lab · Fragmented telemetry frames](../05-bug-hunting-challenges/01-fragmented-frames/README.md) | 08, 13, Journaled database | Byte-by-byte buffer trace | 75 min |
| [Incident lab · Contended ledger transfers](../05-bug-hunting-challenges/02-lock-order/README.md) | Expense tracker, Rate limiter | Wait-for graph and rejected-transfer regression | 95 min |
| [Performance lab · Telemetry report allocation budget](../05-bug-hunting-challenges/03-allocation-budget/README.md) | 07, 12, 13, Memory pool | Before-and-after lookup and copy counters | 105 min |
| [Compiler lab · Pluggable diagnostics sink](../05-bug-hunting-challenges/04-compiler-errors/README.md) | 14, 15, Journaled database | Annotated diagnostic and custom sink regression | 60 min |
| [Ownership lab · Queue handoff and receipt](../05-bug-hunting-challenges/05-ownership-bugs/README.md) | 05, 06, Message broker | Ownership timeline and transfer identity check | 65 min |
| [Lifetime lab · Borrowed metadata lookup](../05-bug-hunting-challenges/06-lifetime-bugs/README.md) | 07, 08, Log analyzer | Lifetime diagram and short-lived query regression | 70 min |
| [Async lab · Canceled frame reads](../05-bug-hunting-challenges/07-async-bugs/README.md) | Job queue, Future executor, Framing lab | Cancellation state diagram and staged polling regression | 120 min |
| [Memory lab · Overlapping buffer compaction](../05-bug-hunting-challenges/08-memory-bugs/README.md) | 06, 08, Memory pool | Raw-pointer safety argument and Miri run | 105 min |

## Suggested routes through the curriculum

- **State and recovery** — Todo, Journaled database, MVCC engine, Quorum
  cache. Capture one timeline that explains what an older reader can see.
- **Concurrency** — Calculator, Task scheduler, Job queue, Message broker,
  and the SPSC queue after the Future executor. Trace which operation
  publishes each piece of state.
- **Systems I/O** — File reader, HTTP client, Threaded server, and the
  reverse proxy after the Allocation lab. Use the Framing lab to practice
  splitting and recombining transport reads.
- **Memory** — TTL cache, Memory pool, Memory audit lab, then the byte arena
  allocator. Read the listed fundamentals before working on pointer or
  allocation invariants.

The numbered prerequisites in these tables refer to the fundamentals table.
The CLI uses the same graph for recommendations. Open any listed project
directly when you already know its prerequisites.

# RustForge

RustForge is a local Rust debugging curriculum. Each challenge is a Cargo
package with an application scenario, a starter defect, observable behavior,
and a journal for your investigation. The catalog has 15 fundamentals
exercises, 29 multi-module projects, and eight debugging labs. Follow the
[roadmap](docs/learning-roadmap.md) or pick a track below.

## First session

Use stable Rust 1.89 or newer with Cargo. Run these commands from this
`rustforge/` directory.

```sh
rustc --version
cargo test --locked
cargo run --locked -p rustforge -- list --level fundamentals
cargo run --locked -p rustforge -- start 01-variables-and-mutability
```

Open [Warehouse stock adjustment](00-rust-fundamentals/01-variables-and-mutability/README.md).
Read the behavior contract, then inspect `src/main.rs` and `src/lib.rs`.
Run the project and capture the first failure in its
[debugging journal](00-rust-fundamentals/01-variables-and-mutability/DEBUGGING_JOURNAL.md).
Give yourself about 15 minutes to reproduce it, explain the cause, and run the
tests after your change.

## Projects and incident labs

| If you want to practice | Start here |
| --- | --- |
| Debug a command-line program across modules | [CLI calculator](01-beginner-projects/01-calculator/README.md) |
| Reconstruct state after a restart or failed write | [Journaled database](02-intermediate-projects/08-simple-database/README.md) |
| Reproduce a concurrency bug with a controlled schedule | [Concurrent rate limiter](03-advanced-projects/08-rate-limiting-service/README.md) |
| Diagnose stale reads and rejected writes across transactions and replicas | [MVCC database engine](03-advanced-projects/03-database-engine/README.md) and [quorum cache](03-advanced-projects/04-distributed-cache/README.md) |
| Trace pinned futures and wake notifications | [Manual future executor](04-expert-projects/04-mini-runtime/README.md) |
| Debug atomics, memory layout, and shared buffers | [SPSC ring queue](04-expert-projects/03-lock-free-queue/README.md), [byte arena allocator](04-expert-projects/02-custom-allocator/README.md), and [reverse proxy core](04-expert-projects/05-high-performance-proxy/README.md) |
| Diagnose an incident and write a handoff | [Eight debugging labs](docs/learning-roadmap.md#incident-and-debugging-labs) |

From the workspace root, list the labs and open the telemetry incident:

```sh
cargo run --locked -p rustforge -- list --level bug-hunting
cargo run --locked -p rustforge -- start 01-fragmented-frames
```

Each incident lab includes a handoff exercise. Save your trace, reproduction
or measurements in the journal and add the requested regression test.

## Work through a challenge

1. Use `start`, then read the README and trace one input through the source.
2. Run the program and its tests. Record the smallest input or command that
   reproduces the failure.
3. Form a hypothesis and test it. Open the next hint when you need help.
4. Make a focused change and add a regression test for the case you studied.
5. Run the full challenge suite and review the diff. Use `cargo clippy` and
   `cargo fmt --check` from the challenge directory.
6. Finish the journal entry and use `complete`. RustForge reruns the package
   tests before recording a completion.

Each challenge accepts ordinary Cargo commands from its own directory. At the
workspace root, Cargo defaults to the two tool packages so you can build and
test the CLI while exercises are broken.

If you want the shorter commands, install the CLI locally from this directory.

```sh
cargo install --locked --path tools/rustforge-cli

rustforge list
rustforge start 01-variables-and-mutability
rustforge check 01-variables-and-mutability
rustforge test 01-variables-and-mutability
rustforge hint 01-variables-and-mutability --level 1
rustforge status
rustforge next
```

The installed CLI finds the workspace from this directory or any challenge
directory below it. Progress is stored in the workspace's ignored
`.rustforge/progress.json`. When two challenges share a short name, use the
full identifier printed by `list`.

## Guides

- [Learning roadmap and prerequisites](docs/learning-roadmap.md)
- [Rust concepts map](docs/rust-concepts-map.md)
- [Practical debugging guide](docs/debugging-guide.md)
- [Testing guide](docs/testing-guide.md)
- [Common diagnostics and runtime errors](docs/common-errors.md)
- [Progress tracker](docs/progress-tracker.md)
- [Contributing and starter verification](CONTRIBUTING.md)
- [Proposed browser IDE and mock interview platform](docs/web/product-and-design.md)

# RustHunt

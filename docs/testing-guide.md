# Testing methodology

Unit tests exercise a small behavior near its source. Integration tests
exercise the library as another crate sees it. Start with an ordinary example,
try a boundary discovered in the README, then keep a regression test that
would fail if the original defect returned.

From a challenge directory:

```sh
cargo check
cargo test --lib
cargo test --test integration_tests
cargo test --test integration_tests operational_example -- --exact
cargo test
cargo clippy
cargo fmt --check
```

Run `cargo test -- --show-output` when you want diagnostic output from both
passing and failing tests.

A compiler starter is ready for its behavior tests after the crate compiles.
A runtime or logic starter reaches the test runner and reports a panic or
assertion difference. Errors such as missing Cargo, unavailable dependencies,
or an invalid manifest come from a different layer. At the RustForge root,
`cargo test --locked` checks the tools. Maintainers can use
`cargo run --locked -p rustforge -- verify` to confirm the expected diagnostic
or failing test names for each untouched starter.

Write regressions in terms of inputs and observable outputs or state changes.
For a boundary, test both sides when feasible. When the code is concurrent,
coordinate with explicit synchronization and use controlled clocks for logic
that depends on time.

## Reproduce incidents with controlled inputs

- In the rate limiter, a barrier guarantees both callers finish preflight
  before either spends quota. Repeat the same interleaving after a fix.
- In the job queue, preload work and drop a reply receiver to model
  cancellation. Close the submission channel explicitly to test draining.
- In the framing lab, split the same fixture at each byte boundary and check
  that reconstructed output is independent of chunking.
- In the allocation lab, compare logical lookup counts at different
  cardinalities and check the ownership of retained data. The counters are
  deterministic and can be asserted in ordinary tests.

For optional background on the async examples, see the
[Tokio channel guide](https://tokio.rs/tokio/tutorial/channels). The lockfile
records the tested Tokio version. The queue, crawler, and cancellation lab use the current-thread runtime and sync APIs.

## Phase validation

Run from the RustForge root:

```sh
cargo fmt --all --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -p rustforge -- verify
```

Cargo defaults to the CLI and test-runner packages for check, Clippy and test.
`verify` walks the full catalog, matching compiler diagnostics for
compiler-blocked challenges and test failures for the other starters. For
a deeper check of a compilable package, run `cargo clippy --all-targets -- -D warnings`
from its directory. Run both sets of checks on the untouched starter before
changing its catalog entry.

The async cancellation lab forces a precise pending state by polling the
future once and dropping it. The file watcher uses fixture snapshots and a
temporary directory to exercise actual I/O. The threaded server validates a
loopback round trip on an ephemeral socket. Its TCP tests set I/O deadlines.

The only unsafe block added for the curriculum's memory audit lives in the
[buffer compaction lab](../05-bug-hunting-challenges/08-memory-bugs/README.md).
Run the documented Miri command for the raw-helper tests. Miri covers the
cases exercised under its interpreter.

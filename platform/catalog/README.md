# RustForge browser catalog

The exporter reads the explicitly reviewed file list in `src/allowlist.rs` and
creates `web/src/generated/catalog.json`. All listed challenges include their
real public source, manifest, official tests, fixtures, and hints. Source files
are editable; manifests, official tests, and fixtures are read-only. Adding a
curriculum file requires reviewing and explicitly listing it; journals and
unlisted files are never imported.

`workspaceAvailable` indicates an editing workspace; `executionAvailable` is
false for all challenges. `available` retains its existing meaning: one of the
two recorded starter previews is present. Their actual Rust 1.89.0 output and
self-contained, dependency-free Cargo bundles in `bundles/` are preserved.
Other workspaces have a null `sample` and empty `samples`; their content hashes
identify browser data, not qualified runner releases. No preview runs learner
edits. Hosted execution requires separately qualified isolated workers.

From the RustForge root:

```sh
rustup toolchain install 1.89.0
cargo +1.89.0 run --locked --manifest-path platform/catalog/Cargo.toml
cargo +1.89.0 run --locked --offline --manifest-path platform/catalog/Cargo.toml -- --check
```

The exporter runs the two reviewed starter packages from fresh temporary
directories. It verifies the compiler diagnostic or failed tests against each
starter manifest before publishing the captures. Timings, build progress and
absolute target paths are omitted from the captured transcript.

`--check` reproduces the captures and compares the generated assets without
writing them. The release manifests retain baseline expectations and the editable
file list. Only public teaching material and the actual observed starter results
are included in the browser data. `cargo test --manifest-path platform/catalog/Cargo.toml`
checks allowlist completeness and browser-data parity without executing labs.

On a dedicated Linux ARM64 host with Rust 1.89.0 installed, run:

```sh
cargo +1.89.0 run --locked --offline --manifest-path platform/catalog/Cargo.toml -- --check-arm64
```

This checks the two embedded, trusted starter bundles in temporary directories
against their expected compiler and test failures and the pinned lockfiles. It
does not run learner edits, publish ARM releases, or qualify gVisor isolation.
It refuses non-ARM64 toolchains. The production runner remains disabled until
the ARM release profile and isolation checks are completed.

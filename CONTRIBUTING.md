# Contributing to RustForge

Design each challenge around a plausible incident or product requirement. Give
the learner an observable contract, representative input, and boundary cases.
Keep prerequisites specific to the task so multiple study paths stay open.

## Challenge files

- Give the package a unique name and add it to the workspace members.
- Document the behavior, run commands, difficulty, estimated duration, number
  of defects, and limitations in the challenge README. Describe the goal
  without identifying the failing branch or giving the patch.
- Keep three hints in `hints/`. Move from conceptual direction to a targeted
  investigation and then to technical guidance.
- Include a blank `DEBUGGING_JOURNAL.md` with the seven investigation prompts.
- Add meaningful unit and integration tests. Test the public contract across
  package boundaries. Small exercises can supply representative data directly
  in their tests. Use a fixture when the input format or bytes matter.
- Register the challenge in `.rustforge/challenge.toml`. Use the format below.

```toml
id = "fundamentals/00-example"
title = "Example challenge"
level = "fundamentals"
minutes = 20
bugs = 1
prerequisites = []
concepts = ["A Rust concept"]
objectives = ["A skill the learner can demonstrate"]

[starter]
kind = "tests"
failures = ["operational_example"]
```

A compiler baseline uses the same metadata with a `[starter]` table containing
`kind = "compiler"` and a rustc `code` such as `E0000`. Phase 1 compiler
baselines each expect one distinct diagnostic. Test baselines list the
expected failing libtest names, including module paths for unit tests when
applicable. Give tests distinct names across targets.

Supported directory groups and level names are listed in
[the roadmap](docs/learning-roadmap.md). A challenge ID is its level and
directory basename. Prerequisites use full IDs. The catalog checks required
files, duplicate IDs, and missing or cyclic prerequisites when it loads.

## Validate the untouched starters

```sh
cargo fmt --all --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -p rustforge -- verify
```

Run these from the RustForge root. The first command covers every member.
Check, Clippy, and test use the default tool members. `verify` selects
challenges individually. It compares structured rustc diagnostics for
compiler baselines. For behavior baselines it requires a successful test
build, then checks the named failures from Cargo's full suite. Tooling and
build failures without the expected evidence fail verification. Use a fresh
starter checkout to verify the curriculum after learners have made fixes.

For concurrency exercises, prefer synchronization points or injected time over
sleeps. For systems exercises, document safety invariants wherever unsafe
code is necessary and validate those invariants before distributing starters.

# Progress tracker

Run these commands from the RustForge root or an exercise directory.

```sh
rustforge start 01-variables-and-mutability
rustforge status
rustforge next
rustforge complete 01-variables-and-mutability
```

You can use `cargo run --locked -p rustforge --` in place of `rustforge` when
working from the root without an installed CLI.

`start` records an exercise as in progress. `next` prefers an in-progress
exercise with completed prerequisites, then suggests the first ready exercise
in curriculum order. You can still pick any challenge directly. `complete`
runs its Cargo tests and records completion after a successful run. Progress
records your last marked state, so rerun tests when revisiting prior work.

The local state lives in the workspace's ignored `.rustforge/progress.json`.
Keep the individual `DEBUGGING_JOURNAL.md` beside each project. Copy its
seven prompts for each defect investigated. Keep the evidence, explanation,
and regression test together so you can revisit the reasoning later.

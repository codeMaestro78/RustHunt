# Snapshot file system watcher

A release tool compares directory scans to detect changes before republishing an index.

## Expected behavior

Report added and modified paths in sorted order followed by removed paths in sorted order. A same-size content edit still counts as modified. A move is represented as an addition and removal. A scan reports I/O errors.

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
- Prerequisites — `fundamentals/12-collections`, `beginner/06-file-reader`, `intermediate/05-in-memory-cache`
- Concepts — file system snapshots, fingerprints, PathBuf, deterministic change detection
- Debugging objective — Compare complete snapshots and reproduce edits that timestamps or lengths alone can miss.

## Known limitations

Polling model for direct regular files. Hidden regular files count. Directories and symbolic links are ignored. Callers keep the directory stable during a scan. Use two directory paths as CLI arguments to compare actual scans.

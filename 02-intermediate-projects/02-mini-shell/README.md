# Pipeline mini shell

A report author runs a tiny shell with four builtins: echo, upper, grep, and count.

## Expected behavior

Double quotes group literal text. A backslash preserves the following character. Only unquoted, unescaped pipes separate stages. Each command consumes the output of the previous stage, with the initial input supplied to the first command. Reject missing stages and unsupported commands.

## Run and test

From this directory:

```sh
cargo run -- 'echo "daily report" | upper'
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Intermediate
- Estimated time — 75 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/13-strings`, `fundamentals/15-modules`, `beginner/01-calculator`
- Concepts — lexical state, quoted words, pipeline data flow, Result propagation
- Debugging objective — Separate tokenization failures from execution failures in an in-process pipeline.

## Known limitations

All commands are in process. There are no subprocesses, expansions, redirects, inherited environment access, or untrusted shell execution.

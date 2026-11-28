# CLI calculator

A terminal calculator evaluates one signed integer expression for a reconciliation workflow.

## Expected behavior

Accept two signed i64 operands and one of +, -, *, and /, separated by whitespace. Preserve operand order. Division truncates toward zero. A zero divisor returns DivisionByZero, arithmetic outside i64 returns Overflow, and malformed tokens or operators return the appropriate typed error.

## Run and test

From this directory:

```sh
cargo run -- "30 - 12"
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 35 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/02-primitive-data-types`, `fundamentals/03-functions`, `fundamentals/14-error-handling`
- Concepts — command-line arguments, checked arithmetic, typed errors
- Debugging objective — Trace tokens through parsing and execution, then separate invalid arithmetic inputs from range errors.

## Known limitations

One binary operation per invocation. Expressions have no parentheses or precedence rules.

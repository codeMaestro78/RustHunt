# Weather station temperature converter

A weather station CLI accepts a reading in any of three scales and displays Celsius.

## Expected behavior

Accept a finite number followed by C, F or K. The library converts between all three scales. 68 F is 20 C. Absolute zero is valid and temperatures below it return an error. Inputs and outputs must be finite.

## Run and test

From this directory:

```sh
cargo run -- "68 F"
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Beginner
- Estimated time — 35 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/02-primitive-data-types`, `fundamentals/03-functions`, `fundamentals/04-control-flow`, `fundamentals/14-error-handling`
- Concepts — floating-point formulas, enum dispatch, physical boundaries
- Debugging objective — Trace a parsed reading through scale conversion and its lower limit.

## Known limitations

The CLI displays Celsius to two decimal places. Library answers are floating-point approximations.

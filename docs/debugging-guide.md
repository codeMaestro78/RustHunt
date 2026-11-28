# Practical Rust debugging

## Capture the symptom

Start from the challenge directory. Record the input, output, and exact command
in its journal.

```sh
cargo check
cargo run
cargo test
```

When a compiler diagnostic has a code, read its primary span, then read the
secondary spans in order. Ask what value, reference, or type connects them.
Use `rustc --explain E0382` as a model for looking up a diagnostic code.

For a panic, rerun the smallest case with a backtrace.

```sh
RUST_BACKTRACE=1 cargo run
RUST_BACKTRACE=1 cargo test --test integration_tests boundary_case -- --exact
```

Find the first frame that belongs to your challenge. Inspect the values
there and trace how they reached the reported line.

## Inspect the inputs and state

Write down expected intermediate values first. Compare them against
`dbg!(&value)` or a temporary `eprintln!` near the point of divergence.
Passing a reference to `dbg!` is handy when you want to continue using an
owned value. Remove temporary diagnostics after the investigation. As projects
grow, use structured logs for events and tracing spans to follow operations
across workers.

For a compilable application, build in debug mode with `cargo build`. Find the
binary named by the package's manifest in the workspace's `target/debug`
directory, or in your configured Cargo target directory. With GDB or LLDB
installed, launch `rust-gdb PATH_TO_BINARY` or `rust-lldb PATH_TO_BINARY`.
Set a breakpoint in a named function or at a source line, run the program, and
inspect locals as you step through the failing computation.

## Close the investigation

Make one change that follows from the evidence. Put the original failure into
a regression test, rerun the complete package suite, and review the diff.
Use the journal to capture the Rust concept and the earliest evidence that
would have led you to the cause.

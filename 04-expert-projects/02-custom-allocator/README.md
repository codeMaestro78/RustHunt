# Layout-aware byte arena allocator

A fixed-capacity byte arena allocates reusable ranges for variable-size data records.

## Expected behavior

Use the first free span that can satisfy size and alignment. Support positive sizes with power-of-two alignment up to 64 bytes. Split unused spans and coalesce adjacent free spans. Released allocation tokens cannot access memory again.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Expert
- Estimated time — 145 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/08-slices`, `expert/01-memory-pool`, `bug-hunting/08-memory-bugs`
- Concepts — std::alloc::Layout, alignment, span splitting and merging, allocation lifetimes
- Debugging objective — Check that each allocation respects its layout and that released adjacent spans can satisfy larger requests.

## Known limitations

This arena returns byte slices. It does not install a global allocator or construct typed objects. Use tokens with their originating arena. Recycled contents are unspecified and capacity is meant for small teaching fixtures.

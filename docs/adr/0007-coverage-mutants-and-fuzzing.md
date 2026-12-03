# 0007 Measure coverage, mutants and fuzzing

## Context

The owner wants excellent tests. post adds a fuzz target for each parser. Coverage shows code
that no test runs. Mutation tests show tests that do not check results.

## Decision

- `cargo xtask coverage` runs `cargo llvm-cov nextest` and reads the JSON summary.
- Each crate must have 95% or more of its lines and 90% or more of its regions covered.
- The `-sys` crates, `xtask` start code and thin `main.rs` files are not in the gate.
- Each parser and each reader has a fuzz target. Short fuzz runs are tests. Long runs come
  before each minor version.
- cargo-mutants tests the changed code at each patch bump and all code before each minor bump.
- Tests that need a real R run only with `cargo xtask r-tests`.

## Consequences

- New code needs tests before it can be pushed.
- Code that the tests cannot reach must move to a `-sys` crate or get a test.

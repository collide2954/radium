# 0005 Write no comments in code

## Context

The owner does not want comments in code. Names, types, tests, specifications and documents must
explain the code.

## Decision

- Rust files have no `//`, `///`, `//!` or `/* */` comments and no `doc` attributes.
- TOML files have no `#` comments.
- The comment scanner in `xtask` uses a small lexer. It knows strings, raw strings, byte strings,
  C strings, char literals, lifetimes, raw identifiers and nested block comments.
- The Clippy lints `missing_errors_doc` and `missing_panics_doc` are off.
- Unsafe code has no `SAFETY` comments. Each unsafe call is in a small safe function. Its name
  tells the condition that makes the call correct.
- The tools remove the `// verus!` marker that verusfmt adds after each block.

## Consequences

- The reasons for the code are in the ADRs, the brief and the tests.
- Third-party notices go in credit files, not in the code.

# 0002 Pin the Rust toolchain to Verus

## Context

Verus checks Rust code with a fixed Rust compiler. Verus 0.2026.11.22 requires Rust 1.100.0. If
the build used a different compiler, code could compile but fail in Verus. analemma uses this
pair on the reference machine.

| Item | Version | Source |
| --- | --- | --- |
| Verus binary release | 0.2026.11.22.1ce6a59 | analemma ADR 0003 |
| `vstd` on crates.io | 0.0.0-2026-11-29-0413 is the newest | crates.io API, 2026-12-03 |
| Iced | 0.14.0 is the newest | crates.io API, 2026-12-03 |

## Decision

- `rust-toolchain.toml` pins Rust 1.100.0 with the components rustfmt, clippy and llvm-tools.
- Change the Rust version only when the pinned Verus release changes. Change both in one commit.
- The workspace uses edition 2024 and resolver 3. All crates use the workspace lints.
- `.cargo/config.toml` sets 4 build jobs. Dependencies build without debug information.
- `cargo xtask` runs from a separate target folder (`target/xtask`). A running hook does not lock
  the files of the normal build.

## Consequences

- One compiler makes the build, the tests, the coverage and the proofs.
- New language features come only when Verus supports them.
- The brief records a check for a newer Verus release in `[pending_review]`.

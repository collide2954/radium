# 0022 Pin the gate tools in xtask

## Context

The gates need Verus, cargo-deny, cargo-machete and cargo-llvm-cov on Windows, macOS and Linux.
The work computer of the owner installs software only through scoop and gives no admin rights.
Each session and each CI run must use the same tool versions. ADR 0007 named cargo-nextest for
the coverage run. Nextest is one more tool, and the standard test runner gives the same coverage
data.

## Decision

- `xtask/src/tools.rs` pins the version of each gate tool.
- `cargo xtask tools` installs cargo-deny, cargo-machete and cargo-llvm-cov with
  `cargo install --locked --root .tools`. It needs no admin rights.
- `cargo xtask tools` downloads the pinned Verus release with `curl`. It checks the SHA-256 of
  the archive with the SHA-256 code in `xtask` before it unpacks the archive. Linux uses `unzip`.
  macOS and Windows use the `tar` of the system. All three systems include these programs.
- The gates put `.tools/bin` and the Verus folder at the start of `PATH`.
- `cargo xtask coverage` runs `cargo llvm-cov` with the standard test runner. This record
  replaces the nextest part of ADR 0007.
- The `xtask` library has tests and is in the coverage gate. The command layer in
  `xtask/src/main.rs` and `xtask/src/cli` starts processes and is not in the coverage gate.

## Consequences

- A change of a tool version is a change of `xtask/src/tools.rs`. CI keys its cache on this file.
- A new Verus release needs four new checksums, one for each archive.
- Verus has no release for Linux on ARM. The proofs do not run there.

# 0017 Read and write own formats without serde

## Context

radium reads and edits `pixi.toml` and its settings file. An edit must keep the comments and the
layout of the user. The IDE and the kernel need a binary protocol. The owner prefers own formats
with proofs.

## Decision

- `radium-toml` is a lossless TOML reader and writer. It keeps comments, spaces and the order of
  keys. An edit changes only the affected text.
- `radium-protocol` is a binary codec for the messages between the IDE and the kernel. Each
  message has a version and a length.
- Verus proves both: the reader gives back each value that the writer writes, and an unchanged
  document prints back byte for byte.
- Each reader has a fuzz target.
- radium does not use serde. Only `radium-env` uses serde, inside rattler.

## Consequences

- No serde in the IDE, the kernel or the formats.
- The TOML reader must follow the TOML 1.0 specification fully.

# 0016 Keep text in an own Verus-proved rope

## Context

The text model is the part where a bug can lose the work of a user. Verus proves all code
without input or output (ADR 0003). ropey is a common rope crate, but its code has no proof.

## Decision

- `radium-text` has our own balanced rope of UTF-8 chunks.
- Each node keeps the byte count, the line count and the UTF-16 count of its subtree, so that
  radium converts between offsets, lines, columns and UTF-16 positions quickly.
- Verus proves that each edit gives the expected text, that each conversion of positions is
  correct, and that the chunks stay valid UTF-8.
- The history keeps edits as a tree. Verus proves that undo gives back the earlier text.

## Consequences

- The core of the editor has a proof from the start.
- The rope must be fast without the tricks of unchecked code. Benchmarks check large files.

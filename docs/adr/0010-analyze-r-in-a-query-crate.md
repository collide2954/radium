# 0010 Analyze R in an in-process query crate

## Context

The owner wants the language intelligence to be our own, without the R `languageserver` package.
apollo, a project of the owner, gives editors an `apollo-query` crate: a `Session` keeps a cache
and checks each new version of a file, and an `Analysis` gives the facts. Its LSP crate is a thin
adapter. ark builds its LSP in Rust beside its kernel, because good facts need the live session.

## Decision

- The `radium-query` crate gives the editor all facts about R code.
- A `Session` keeps a cache and checks each new version of a file. An `Analysis` gives
  diagnostics, the outline, completion candidates, definitions, references and help.
- The analysis merges static facts from the syntax tree with live facts from the kernel, for
  example the columns of a data frame.
- The editor calls the crate directly. radium does not use the LSP protocol.
- All offsets are byte offsets. A span contains its start but not its end.
- An LSP adapter crate is possible later for other editors.

## Consequences

- No JSON and no extra process between the editor and the analysis.
- The static part of the analysis has no input or output, so Verus proves it (ADR 0003).
- Other editors cannot use radium's analysis until an adapter exists.

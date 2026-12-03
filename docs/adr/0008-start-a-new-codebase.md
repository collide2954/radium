# 0008 Start a new codebase

## Context

oxmacs is an Emacs-style editor of the owner in Rust and Iced. It has an R plugin and a pixi
plugin in its own language, Ox. The R plugin starts R as a text process and uses outside tools:
the R `languageserver` package, the `air` formatter and tree-sitter-r. oxmacs follows less strict
rules: it permits comments, has no coverage gate and has no proofs.

## Decision

- radium is a new codebase under its own rules.
- Ideas and code from oxmacs come over only test-first, written again under these rules.
- radium does not depend on oxmacs crates.

## Consequences

- Each part of radium has tests, proofs where possible and no comments from the start.
- Work that oxmacs already has, for example the Iced editor view, takes time again.

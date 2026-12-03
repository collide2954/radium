# 0011 Parse R with an own lossless parser

## Context

Highlighting, folding, indentation, formatting and analysis all need the syntax of R. tree-sitter-r
exists, but it is C code, and the owner wants our own parser.

## Decision

- `radium-syntax` has a hand-written R lexer and a hand-written parser.
- The syntax tree is lossless. It keeps each byte of the text, also the trivia.
- The parser tolerates errors. Text that it cannot read goes into an error node, and the parser
  continues.
- After an edit, the parser reparses only the changed part of the tree.
- The lexer and the parser have fuzz targets. Verus proves them (ADR 0003).
- The tree prints back to the same text, byte for byte. A property test and a proof check this.

## Consequences

- One tree serves the highlighter, the formatter, the linter and the query crate.
- The parser must follow the grammar of each new R version, for example new operators.

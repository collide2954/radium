# 0023 Keep the syntax tree as a flat list of entries

## Context

ADR 0011 asks for a lossless syntax tree with a proof that the tree prints back to the same text.
A tree of nodes with child vectors is a recursive data type. Proofs about recursive data types in
Verus need more lemmas, and each node needs its own allocation. rust-analyzer and rowan show that
a parser can emit a flat list of events and build the tree later.

## Decision

- The syntax tree is one `Vec` of entries. An entry is the start of a node, a token or the end of
  a node. The entries are in the order of the text.
- The parser is a recursive descent parser with operator precedence. It adds the start entries of
  binary and postfix nodes in one step at the end of each loop, so that the work stays linear.
- The parser stops the nesting at 256 levels. Deeper text goes into error nodes, so that a deep
  file cannot overflow the stack.
- Verus proves that the tokens of the tree are the tokens of the lexer in the same order, that the
  starts and the ends balance, and that the parser stops on each input.
- Trivia goes into the node that is open when the parser meets it.

## Consequences

- The tree has no hole between the text and the tokens: the proof covers each byte.
- Code that needs parents or children walks the entries. A tree view on top of the entries can
  come later.
- A node can end with trivia, for example a comment after the last token of an expression.

# 0025 Match candidates with literal components in any order

## Context

ADR 0015 asks for a minibuffer in the style of vertico and orderless. The owner uses orderless
in Emacs. The minibuffer needs a matcher that selects the candidates for the input of the user.

| Fact | Value | Source |
| --- | --- | --- |
| orderless input | the input splits at spaces into components; a candidate must match each component, in any order | <https://github.com/oantolin/orderless>, <https://elpa.gnu.org/devel/doc/orderless.html> |
| orderless default styles | only `orderless-literal` and `orderless-regexp` since January 2022 | <https://elpa.gnu.org/devel/doc/orderless.html> |
| orderless case | smart case: a component with an upper-case letter matches case-sensitively | <https://github.com/oantolin/orderless> |
| vertico sort | `vertico-sort-history-length-alpha`: history first, then short candidates, then by name | <https://github.com/minad/vertico> |

## Decision

- The crate `radium-completion` holds the pattern and the filter.
- A pattern splits the input at spaces into components. A candidate matches when it contains
  each component as a literal part, in any order.
- A component without an ASCII upper-case letter matches with ASCII case folding. A component
  with an upper-case letter matches exactly. Letters outside ASCII match exactly.
- The filter keeps the order of the candidates. The minibuffer sorts the candidates.
- Verus proves that `matches` is true exactly when each component occurs in the candidate, and
  that `filter` gives exactly the indexes of the matching candidates, in order.

## Consequences

- The matcher has no regular expressions, no initialisms and no flex style in this version.
  They can come later as more styles of a component.
- The search is simple and takes time in proportion to the length of the candidate times the
  length of the component. This is fast for names and paths.
- The view needs the positions of the matches to give them a face. This comes with the
  minibuffer.

# 0062 Sort and reverse lines

## Context

R scripts often start with a block of `library()` calls, and users keep them in order. Emacs
sorts the lines of the region with `M-x sort-lines` and reverses them with
`M-x reverse-region`.

| Fact | Value | Source |
| --- | --- | --- |
| Sort | `sort-lines` sorts the lines of the region in ascending order | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Case | `sort-fold-case` is `nil`, so the order uses the character codes and capitals come first | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Reverse | `reverse-region` reverses the order of the lines in the region | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Keys | the two commands have no default keys | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |

## Decision

- `M-x sort-lines` sorts the lines between the mark and the point by the order of their
  bytes. For UTF-8, this is the order of the character codes, as in Emacs.
- `M-x reverse-region` reverses the order of the same lines.
- The line feeds stay in place: a last line with no line feed stays with no line feed.
- Each command is one change. The point keeps its offset.
- With no mark, the echo area shows `The mark is not set now, so there is no region`. A
  directory buffer gives `Buffer is read-only`.

## Consequences

- There is no descending sort with a prefix argument, no fold of case and no sort by fields
  yet.
- The code is in `radium-ui`, so Verus does not check it. The tests check it.

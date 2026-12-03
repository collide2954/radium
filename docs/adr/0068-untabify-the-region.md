# 0068 Untabify the region

## Context

R style guides use spaces and no tabs, and lintr reports tabs in the indentation. Code from
other editors can have tabs. Emacs changes the tabs in the region to spaces with
`M-x untabify`.

| Fact | Value | Source |
| --- | --- | --- |
| Command | `untabify` converts all tabs in the region to spaces and keeps the columns | <https://github.com/emacs-mirror/emacs/blob/master/lisp/tabify.el> |
| Tab width | the default of `tab-width` is 8 | <https://github.com/emacs-mirror/emacs/blob/master/src/buffer.c> |
| Lint | the default linters of lintr include `whitespace_linter`, which reports tabs | <https://lintr.r-lib.org/reference/default_linters.html> |

## Decision

- `M-x untabify` replaces each tab in the region with spaces up to the next tab stop. Tab stops
  are at each 8 columns from the start of the line, as the default `tab-width` of Emacs.
- Tabs before the region start, on the same line, count for the columns, but they do not
  change.
- The point stays on the same text. A point just before a tab stays before the spaces.
- There is no prefix argument yet, so there is no whole-buffer variant. There is no key, as in
  Emacs.
- Without a mark, the command gives `The mark is not set now, so there is no region`. A
  read-only buffer gives `Buffer is read-only`.

## Consequences

- The change is one undo step.
- Each character counts as one column, so a wide character before a tab can give a different
  column than in Emacs.
- The code is in `radium-ui`, so Verus does not check it. Tests check it.

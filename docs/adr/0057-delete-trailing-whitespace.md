# 0057 Delete trailing whitespace

## Context

Trailing blanks and blank lines at the end of a file make noise in diffs. The default linters
of lintr report trailing whitespace in R code. Emacs removes it with
`delete-trailing-whitespace`.

| Fact | Value | Source |
| --- | --- | --- |
| Command | `M-x delete-trailing-whitespace`, with no default key | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Range | the active region, or else the whole buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| End lines | with `delete-trailing-lines` (default `t`), on the whole buffer, the blank lines at the end go and one line feed stays | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Linter | `trailing_whitespace_linter` is a default linter of lintr | <https://lintr.r-lib.org/reference/default_linters.html> |

## Decision

- `M-x delete-trailing-whitespace` deletes the spaces and tabs at the end of each line. With an
  active region, it changes only the lines that end in the region.
- On the whole buffer, the blank lines at the end go, and one line feed stays.
- All the deletions are one change of the buffer, so one undo restores them. The point stays
  with its text.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- There is no option to keep the blank lines at the end, and no hook that runs the command
  before a save.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved `change` of
  `radium-buffer`. The tests check it.

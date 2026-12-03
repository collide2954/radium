# 0056 Delete blank lines

## Context

R scripts collect runs of blank lines after edits. Emacs removes them with one key.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x C-o` runs `delete-blank-lines` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| On a blank line | delete all blank lines around it and keep one | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| On an isolated blank line | delete that line | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| On a line with text | delete the blank lines directly after it | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| At the end | a blank last line at the point is deleted too | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `C-x C-o` follows the steps of `delete-blank-lines` in Emacs. A blank line has only spaces
  and tabs, as in ADR 0045.
- The main deletion is one change of the buffer, so one undo restores it. The deletion of a
  blank last line is a second change.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- The command works in all modes, not only in R code.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved `change` of
  `radium-buffer`. The tests check it.

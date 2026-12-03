# 0058 Go to a character position

## Context

Some tools give a character position, not a line. `C-x =` shows the position of the point
(ADR 0053). Emacs moves to a position with `M-g c`. radium has `M-g g` for lines.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-g c` runs `goto-char` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Prompt | `Go to char: ` reads a natural number | <https://github.com/emacs-mirror/emacs/blob/master/src/editfns.c> |
| Position | 1 is the start of the buffer; a position after the end goes to the end | <https://github.com/emacs-mirror/emacs/blob/master/src/editfns.c> |

## Decision

- `M-g c` shows `Go to char: ` in the minibuffer. `RET` moves the point to that character
  position. Position 1 is the start of the buffer. Positions count Unicode scalar values, as
  `C-x =` does (ADR 0053).
- 0 goes to the start. A position after the end goes to the end.
- Text that is not a number keeps the minibuffer open, as for `M-g g`.
- The command does not set the mark, as in Emacs.

## Consequences

- There is no prefix argument and no default from the number at the point.
- The code is in `radium-ui`, so Verus does not check it. The tests check it.

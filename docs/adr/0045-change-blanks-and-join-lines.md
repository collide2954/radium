# 0045 Change blanks and join lines

## Context

Four small Emacs commands change blanks or open a line. Users of Emacs use them each day.

| Fact | Value | Source |
| --- | --- | --- |
| `M-m` | `back-to-indentation` moves to the first character of the line that is not a blank | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `M-\` | `delete-horizontal-space` deletes all spaces and tabs around the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `M-SPC` | `cycle-spacing`; its first action in `cycle-spacing-actions` is `just-one-space`, then `delete-all-space`, then `restore` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `C-o` | `open-line` inserts a line end and keeps the point before it | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `M-^` | `delete-indentation` joins the line to the line before; `fixup-whitespace` leaves one space, or none at a line end, before a close character or after an open character; the point stays at the join | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |

## Decision

- `radium-buffer` has `back_to_indentation`, `delete_horizontal_space`, `just_one_space`,
  `open_line` and `delete_indentation`. A blank is a space or a tab.
- `M-^` joins the line to the line before and leaves one space at the join. It leaves no space
  at a line end, before `)`, `]` or `}`, or after `(`, `[` or `{`. On the first line it gives
  no change, so the dispatcher refuses it.
- `M-SPC` runs `just-one-space`. It replaces the blanks around the point with one space and puts
  the point after it. When there is one space already, only the point moves.
- `M-\` with no blanks around the point gives no change, so the dispatcher refuses it.
- Each command that changes the text is one undo step.

## Consequences

- `M-^` has no prefix argument and does not join the lines of an active region yet. It does not
  use the expression prefix rule of `fixup-whitespace`, because `'` starts a string in R.
- A second `M-SPC` does not delete the space, and a third does not restore the blanks, as
  `cycle-spacing` does. There is no prefix argument.
- On Windows, the system can take `Alt+Space` for the window menu.
- Verus proves that the scans stop and do not overflow, that the motion keeps the text and the
  mark, and that a command that fails keeps the text. It does not prove which blanks the
  commands remove. The tests check this.

# 0045 Change blanks and open lines

## Context

Four small Emacs commands change blanks or open a line. Users of Emacs use them each day.

| Fact | Value | Source |
| --- | --- | --- |
| `M-m` | `back-to-indentation` moves to the first character of the line that is not a blank | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `M-\` | `delete-horizontal-space` deletes all spaces and tabs around the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `M-SPC` | `cycle-spacing`; its first action in `cycle-spacing-actions` is `just-one-space`, then `delete-all-space`, then `restore` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `C-o` | `open-line` inserts a line end and keeps the point before it | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `radium-buffer` has `back_to_indentation`, `delete_horizontal_space`, `just_one_space` and
  `open_line`. A blank is a space or a tab.
- `M-SPC` runs `just-one-space`. It replaces the blanks around the point with one space and puts
  the point after it. When there is one space already, only the point moves.
- `M-\` with no blanks around the point gives no change, so the dispatcher refuses it.
- Each command that changes the text is one undo step.

## Consequences

- A second `M-SPC` does not delete the space, and a third does not restore the blanks, as
  `cycle-spacing` does. There is no prefix argument.
- On Windows, the system can take `Alt+Space` for the window menu.
- Verus proves that the scans stop and do not overflow, that the motion keeps the text and the
  mark, and that a command that fails keeps the text. It does not prove which blanks the
  commands remove. The tests check this.

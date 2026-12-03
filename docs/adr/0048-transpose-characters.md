# 0048 Transpose characters

## Context

A typing error often puts two characters in the wrong order. Emacs swaps them with one key.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-t` runs `transpose-chars` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Command | it swaps the characters around the point and moves forward one character; at a line end it swaps the two characters before the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `radium-buffer` has `transpose_chars`. It swaps the character before the point and the
  character after it, and the point goes after both.
- At a line end or at the end of the buffer, it swaps the two characters before the point. The
  point does not move.
- With fewer than two characters to swap, the dispatcher refuses the command and the echo area
  shows `Beginning of buffer`.
- A character is a Unicode scalar value, as for `C-f`. The swap is one change.

## Consequences

- There is no prefix argument, and there is no `M-t` or `C-x C-t` yet.
- Verus proves that a command that fails keeps the text. It does not prove which characters
  change places. The tests check this.

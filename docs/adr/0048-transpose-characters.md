# 0048 Transpose characters, words and lines

## Context

A typing error often puts two characters in the wrong order. Emacs swaps them with one key.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-t` runs `transpose-chars` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Lines | `C-x C-t` runs `transpose-lines`: it swaps the line and the line before, and the point goes after both; on the first line it swaps the first two lines; a last line gets a line feed | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Words | `M-t` runs `transpose-words`: it swaps the word before the point with the word after it, and the point goes after both; with one word, the error is `Don't have two things to transpose` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Command | it swaps the characters around the point and moves forward one character; at a line end it swaps the two characters before the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `radium-buffer` has `transpose_chars`. It swaps the character before the point and the
  character after it, and the point goes after both.
- At a line end or at the end of the buffer, it swaps the two characters before the point. The
  point does not move.
- With fewer than two characters to swap, the dispatcher refuses the command and the echo area
  shows `Beginning of buffer`.
- A character is a Unicode scalar value, as for `C-f`. The swap is one change.
- `M-t` finds the words with the motion of `M-b` and `M-f` (ADR 0039), as `transpose-subr`
  does in Emacs. It swaps the two words and keeps the text between them. The point goes after
  both. With only one word, the echo area shows `Don't have two things to transpose`.
- `C-x C-t` swaps the line of the point and the line before it, as `transpose-lines` does in
  Emacs. The point goes to the start of the line after both. On the first line, the command
  swaps the first two lines. A line with no line feed gets one. The swap is one change. A
  directory buffer gives `Buffer is read-only`.

## Consequences

- There is no prefix argument.
- Verus proves that a command that fails keeps the text. It does not prove which characters
  change places. The tests check this.
- `transpose-words` and `transpose-lines` are in `radium-ui`, so Verus does not check it. It uses the proved `change`
  of `radium-buffer`. The tests check it.

# 0065 Mark a word

## Context

Users select one or more words before they copy, kill or change the case of the text. Emacs
sets the mark after the next word with `M-@`, and each new `M-@` adds one word to the region.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-@` runs `mark-word` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| First use | `push-mark` at the place that `forward-word` moves to, with the region active; `push-mark` shows `Mark set` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Active region | the mark moves one word away from the point: forward if the mark is at or after the point, back if the mark is before the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- Without an active region, `M-@` sets the mark at the end of the next word, makes the region
  active and shows `Mark set`. The point does not move.
- With an active region, `M-@` moves the mark one word away from the point and shows no
  message.
- At the end of the buffer, the mark goes to the point.
- There is no prefix argument yet.

## Consequences

- `M-@ M-@ M-w` copies two words, as in Emacs.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved word motion of
  `radium-buffer`. Tests check it.

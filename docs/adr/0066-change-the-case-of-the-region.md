# 0066 Change the case of the region

## Context

Users change the case of a name or a heading that has more than one word. `M-u`, `M-l` and
`M-c` change one word. Emacs also changes the case of the region.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `C-x C-u` runs `upcase-region` and `C-x C-l` runs `downcase-region`; both are disabled commands, so Emacs asks before the first use | <https://github.com/emacs-mirror/emacs/blob/master/lisp/subr.el> |
| Commands | `upcase-region`, `downcase-region` and `capitalize-region` change the text between the point and the mark | <https://github.com/emacs-mirror/emacs/blob/master/src/casefiddle.c> |

## Decision

- `C-x C-u` upcases the region and `C-x C-l` downcases it. `M-x capitalize-region` capitalizes
  each word in the region with the word rule of `M-c`.
- radium has no disabled commands, so the keys do not ask first. `C-/` undoes the change.
- The point and the mark do not move.
- Without a mark, the command gives `The mark is not set now, so there is no region`. A
  read-only buffer gives `Buffer is read-only`.

## Consequences

- The change is one undo step.
- The code is in `radium-ui`, so Verus does not check it. Tests check it.

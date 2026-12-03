# 0039 Move over words

## Context

Emacs users move and kill by words all the time. Radium had no word commands, and no command
to copy the region or to mark the whole buffer. Emacs finds words with the syntax table of the
major mode.

| Fact | Value | Source |
| --- | --- | --- |
| Word keys | `M-f` `forward-word`, `M-b` `backward-word`, `M-d` `kill-word`, `M-DEL` `backward-kill-word` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Edge | `forward-word` stops at the edge of the buffer when no word follows | <https://github.com/emacs-mirror/emacs/blob/master/src/syntax.c> |
| Backward kills | `kill-region` with the end before the start puts the text before the last kill | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> (`kill-append`) |
| R syntax | `.`, `_` and `$` are symbol characters in S modes, not word characters | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-s-lang.el> |
| R syntax | ESS R mode keeps `_` as a symbol character | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-r-mode.el> |
| Copy | `kill-ring-save` (`M-w`) copies the region, joins a kill directly before it and deactivates the mark | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Whole buffer | `mark-whole-buffer` (`C-x h`) puts the point at the start and the mark at the end | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- A word byte is an ASCII letter, an ASCII digit or a byte of a character that is not ASCII.
  All other bytes, for example `.`, `_` and spaces, are not in words. All modes use this rule.
- `forward-word` skips bytes that are not in words and then the bytes of a word. It stops at
  the end of the buffer when no word follows. `backward-word` does the same backward.
- `kill-word` and `backward-kill-word` kill the same span. They join a kill directly before
  them. A backward kill puts its text before the last kill.
- `C-<right>` and `C-<left>` also move by words.
- `M-w` runs `kill-ring-save` and `C-x h` runs `mark-whole-buffer`, as in Emacs.

## Consequences

- Verus proves that the word commands keep the point and the mark on char boundaries and that
  a kill removes as many bytes as it returns. The position of a word end is checked at run
  time, not proved.
- A non-ASCII punctuation character, for example `“`, counts as a word character. A syntax
  table for each mode can come later.

# 0055 Kill the whole line

## Context

`C-k` kills from the point to the end of the line. Users often must kill a full line, with its
line feed, from any column. Emacs gives `kill-whole-line` for this.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-S-<backspace>` runs `kill-whole-line` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Range | from the start of the line through the line feed, or to the end of the buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Join | the kill joins the kill before it only when the last command was a kill | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Empty last line | the command signals `end-of-buffer` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `C-S-DEL` runs `kill-whole-line`. The key notation of radium writes the Backspace key as
  `DEL`, so `C-S-DEL` is Ctrl+Shift+Backspace.
- The kill goes from the start of the line through its line feed. On the last line with no
  line feed, it goes to the end of the buffer.
- The kill joins the kill before it after `C-k`, `C-w`, `M-d`, `C-M-k`, `M-z` or another
  `C-S-DEL`. After other commands, it starts a new entry.
- On an empty last line, the echo area shows `End of buffer` and the text does not change.
  A directory buffer gives `Buffer is read-only`.

## Consequences

- There is no prefix argument, so the command cannot kill many lines or kill backward.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved `kill_span`. The
  tests check it.

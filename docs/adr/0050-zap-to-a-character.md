# 0050 Zap to a character

## Context

Emacs kills the text up to a character with one key and one character. In R code, users kill
up to a `(`, a `,` or a `)` often.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-z` runs `zap-to-char` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Prompt | `read-char-from-minibuffer` with `Zap to char: ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Range | `kill-region` from the point to the end of the next match, so the character is in the kill | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Case | the search ignores case, but not for a capital letter | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Failure | `search-forward` signals `Search failed: "x"` | <https://github.com/emacs-mirror/emacs/blob/master/src/search.c> |

## Decision

- `M-z` shows `Zap to char: ` in the echo area. The next key gives the character: a printing
  character, `SPC`, `RET` for a line end or `TAB`.
- The kill goes from the point through the next match of the character. A capital letter
  matches only itself. Other letters match both cases, with the matcher of `radium-search`.
- The kill joins the kill before it, as `C-M-k` does (ADR 0043).
- With no match, the echo area shows `Search failed: "x"` and the text does not change.
- Another key, for example `C-g`, stops the command and shows `Quit`.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- There is no prefix argument, so `M-z` cannot zap backward or to the second match.
- There is no history of characters and no `zap-up-to-char` yet.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved search of
  `radium-search` and the proved `kill_span`. The tests check it.

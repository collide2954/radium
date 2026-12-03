# 0042 Replace with questions

## Context

An editor must replace text. Emacs has `query-replace` on `M-%`. It asks at each match.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-%` runs `query-replace` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/replace.el> |
| Prompts | `Query replace: `, then `Query replace FROM with: `; at each match `Query replacing FROM with TO: (? for help) ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/replace.el> |
| Answers | `y` and `SPC` replace, `n` and `DEL` skip, `!` replaces all the rest, `.` replaces and stops, `q` and `RET` stop | <https://github.com/emacs-mirror/emacs/blob/master/lisp/replace.el> (`query-replace-map`) |
| Other keys | a key that is not in `query-replace-map` stops the command and runs as a normal key | <https://github.com/emacs-mirror/emacs/blob/master/lisp/replace.el> |
| Result | `Replaced N occurrence` or `Replaced N occurrences` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/replace.el> |

## Decision

- `M-%` reads the string and the replacement in the minibuffer. An empty replacement is
  correct. An empty string keeps the minibuffer open.
- The search starts at the point and goes forward to the end of the buffer. It uses the byte
  matcher of `radium-search` with the case rule of incremental search: a string with no
  capital letter matches without case.
- The current match has the match shade. The point is at the end of the match.
- `y`, `SPC`, `n`, `DEL`, `!`, `.`, `q`, `RET` and `C-g` act as in Emacs. Another key stops the
  command and runs as a normal key.
- Each replacement is one change, so each undo removes one replacement.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- The replacement does not copy the case of the match, as `case-replace` does in Emacs.
- There is no history of strings, no `^` to go back, no `?` help, no region limit and no
  regular expressions yet.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved search of
  `radium-search`. The tests check it.

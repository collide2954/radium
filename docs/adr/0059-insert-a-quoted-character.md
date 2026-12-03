# 0059 Insert a quoted character

## Context

In R buffers, `TAB` indents and `RET` indents the new line. A user sometimes must insert a
real tab, a form feed or another control character. Emacs reads the next key and inserts it
as a character with `C-q`.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-q` runs `quoted-insert` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Command | it reads one character with `read-quoted-char` and inserts it | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Control keys | a control key gives the control character, for example `C-j` gives a line feed and `C-l` a form feed | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `C-q` shows `C-q-` in the echo area and reads the next key.
- A typed character gives that character. `TAB` gives a tab, `RET` a carriage return, `SPC` a
  space, `DEL` the character 127 and `ESC` the character 27.
- A control key from `C-@` to `C-_` gives the character from 0 to 31.
- Other keys, for example a Meta key, insert nothing and show `Quit`.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- There are no octal digits for a character code and no prefix argument yet.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved `insert` of
  `radium-buffer`. The tests check it.

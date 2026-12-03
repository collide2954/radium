# 0064 Make a buffer read-only

## Context

Users open a file only to read it, and they do not want to change it by accident. Emacs
toggles the read-only state of a buffer with `C-x C-q`. Before this decision, only the
directory buffer was read-only, and each command checked the mode of the buffer.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x C-q` runs `read-only-mode` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Command | `read-only-mode` is a buffer-local minor mode | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Message | a local minor mode shows `Read-Only mode enabled in current buffer` or `... disabled ...` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/easy-mmode.el> |
| Mode line | `%*` gives `%` for a read-only buffer; `%+` gives `*` for a changed buffer, so a changed read-only buffer shows `%*` | <https://github.com/emacs-mirror/emacs/blob/master/src/xdisp.c> |
| Dired | `C-x C-q` in Dired runs `dired-toggle-read-only`, which starts Wdired | <https://github.com/emacs-mirror/emacs/blob/master/lisp/dired.el> |

## Decision

- Each buffer has a read-only flag. The directory buffer starts read-only. Other buffers start
  writable.
- `C-x C-q` toggles the flag and shows the message of Emacs.
- The mode line starts with `%%` for a read-only buffer and `%*` for a changed read-only
  buffer.
- All commands that change the text check the flag and give `Buffer is read-only`.
- In a directory buffer, `C-x C-q` gives `Buffer is read-only`, because radium has no Wdired.

## Consequences

- One flag replaces 19 checks of the buffer mode.
- A file that the user cannot write does not start read-only yet.
- The code is in `radium-ui`, so Verus does not check it. Tests check it.

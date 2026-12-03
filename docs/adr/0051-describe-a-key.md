# 0051 Describe a key

## Context

A user of an Emacs-style editor must find out what a key does. Emacs gives this with the help
keys. radium has many keys now, and the names of the commands are in `M-x`.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `C-h c` runs `describe-key-briefly` and `C-h k` runs `describe-key` in `help-map` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/help.el> |
| Prompt | `Describe the following key, mouse click, or menu item: ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/help.el> |
| Brief answer | `%s runs the command %s` in the echo area | <https://github.com/emacs-mirror/emacs/blob/master/lisp/help.el> |
| No command | `%s is undefined` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/help.el> |
| Typed letters | a letter runs `self-insert-command` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |

## Decision

- `C-h c` and `C-h k` run `describe-key-briefly`. It shows `Describe the following key: `.
  radium has no mouse commands and no menu, so the prompt does not name them.
- The command reads keys until the keys are not a prefix. While it reads a prefix, the echo
  area shows the keys, for example `C-x-`.
- A bound key gives `C-f runs the command forward-char`. One typed character with no binding
  gives `a runs the command self-insert-command`. Other keys give `C-c is undefined`.
- The command does not change the text or the point.

## Consequences

- `C-h k` does not open a help buffer yet. radium has no help buffer and no documentation of
  the commands yet. When it has them, `C-h k` will run `describe-key`.
- The other help keys, for example `C-h f` and `C-h b`, do not exist yet.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved lookup of
  `radium-keymap`. The tests check it.

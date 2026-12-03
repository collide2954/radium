# 0038 Show folders in a directory buffer

## Context

Milestone 1 asks for a directory buffer. In Emacs, `C-x d` runs `dired`. A directory buffer is
read-only and has its own keys.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `RET` (`C-m`) visits the entry, `^` goes up, `g` reads the folder again, `n`, `SPC` and `p` move by lines | <https://github.com/emacs-mirror/emacs/blob/master/lisp/dired.el> (`dired-mode-map`) |
| `q` | the parent of `dired-mode-map` is `special-mode-map`, where `q` runs `quit-window` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/dired.el> |
| Read-only | a change in a read-only buffer signals the error `buffer-read-only` with the message `Buffer is read-only` | <https://github.com/emacs-mirror/emacs/blob/master/src/data.c> |
| Listing | Emacs runs `ls` and shows its long format, with `.` and `..` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/dired.el> |

## Decision

- `C-x d` opens the folder of the current buffer at once. Emacs asks for the folder first.
- The buffer shows the folder name, then `../` when the folder has a parent, then each entry
  of the file system trait (ADR 0029). Each line starts with two spaces. Folders end with `/`.
  The point starts on the first entry.
- The major mode is `Directory`. Its name in the mode line is `Dired`.
- `RET`, `^`, `g`, `n`, `SPC`, `p` and `q` do the Emacs actions when no key sequence is
  pending. `q` puts the buffer at the end of the buffer list and shows the next buffer.
- The dispatcher has a read-only flag. With the flag, a command that changes the text gives
  `Buffer is read-only` and does not run. The UI sets the flag for directory buffers. `TAB`
  gives the same message.
- A second `C-x d` for the same folder shows the existing buffer.

## Consequences

- The listing has no sizes, dates or permissions. Marks, renames, deletes and copies come
  later.
- The read-only flag belongs to the dispatcher and not to the buffer. A future command that
  changes a buffer outside the dispatcher must check the mode too.

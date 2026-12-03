# 0061 Revert a buffer

## Context

Other programs change files on disk: git, a formatter, or R itself. The user must load the
file again into its buffer. Emacs gives `revert-buffer` and, since Emacs 29,
`revert-buffer-quick` on `C-x x g`.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x x g` runs `revert-buffer-quick` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Question | `Revert buffer from file %s? ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Quick form | no question when the buffer has no changes | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| No file | `Buffer does not seem to be associated with any file` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Missing file | `File %s no longer exists!` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |

## Decision

- `M-x revert-buffer` asks `Revert buffer from file /p/a.R? ` with the answers `yes` and `no`,
  as `kill-buffer` does for a changed buffer (ADR 0033).
- `C-x x g` runs `revert-buffer-quick`. It reverts at once when the buffer has no changes, and
  asks the same question when it has changes.
- The revert replaces the text with one change, so `C-/` brings back the old text. The point
  keeps its offset, or goes to the end of a shorter text. The buffer then has no changes.
- In a directory buffer, both commands read the folder again, as `g` does.
- A buffer with no file, a missing file and a file that cannot be read give a message in the
  echo area, and the text does not change.

## Consequences

- There is no automatic revert when the file changes on disk, and no check of the file time.
- The code is in `radium-ui`, so Verus does not check it. It reads files through the file
  system trait, so the tests use files in memory.

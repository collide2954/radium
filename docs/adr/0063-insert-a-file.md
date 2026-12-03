# 0063 Insert a file

## Context

Users copy a template, a licence header or a code snippet from another file into the buffer.
Emacs inserts the contents of a file at the point with `C-x i`.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x i` runs `insert-file` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Command | it inserts the file after the point and sets the mark after the text; the prompt is `Insert file: ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Missing file | `report_file_error ("Opening input file", ...)` gives `Opening input file: No such file or directory, FILE` | <https://github.com/emacs-mirror/emacs/blob/master/src/fileio.c> |

## Decision

- `C-x i` shows the file prompt of `C-x C-f` with `Insert file: ` and the folder of the
  buffer.
- `RET` inserts the text of the file at the point. The point stays before the text and the
  mark goes after it. The region is not active.
- A missing file gives `Opening input file: No such file or directory, /p/x.R`. Other errors
  give the messages of `C-x C-f`. The text does not change.
- A directory buffer gives `Buffer is read-only` and no prompt.

## Consequences

- The insert is one change, so `C-/` removes it.
- The code is in `radium-ui`, so Verus does not check it. It reads files through the file
  system trait, so the tests use files in memory.

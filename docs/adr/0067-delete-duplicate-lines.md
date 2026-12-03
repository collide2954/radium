# 0067 Delete duplicate lines

## Context

Users clean lists of package names, column names or log lines that have copies. Emacs deletes
the later copies of each line in the region with `M-x delete-duplicate-lines`.

| Fact | Value | Source |
| --- | --- | --- |
| Command | `delete-duplicate-lines` keeps the first copy of each line in the region and deletes the later copies; the lines need not be adjacent | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Lines | the command starts at the line that holds the region start and stops at the region end | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Message | `Deleted %d %sduplicate line%s%s` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |
| Read-only | `barf-if-buffer-read-only` stops the command first | <https://github.com/emacs-mirror/emacs/blob/master/lisp/sort.el> |

## Decision

- `M-x delete-duplicate-lines` keeps the first copy of each line in the region and deletes
  each later copy with its line feed.
- It shows `Deleted N duplicate lines`, or `Deleted 1 duplicate line`.
- The point stays on the same text. A point in a deleted line goes to the start of that line.
- There is no prefix argument yet, so there is no backward, adjacent or keep-blanks variant.
- Without a mark, the command gives `The mark is not set now, so there is no region`. A
  read-only buffer gives `Buffer is read-only`.

## Consequences

- The change is one undo step.
- The code is in `radium-ui`, so Verus does not check it. Tests check it.

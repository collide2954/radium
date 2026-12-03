# 0041 Comment R lines

## Context

R users comment and uncomment lines all the time. Emacs has `comment-line` on `C-x C-;`.
ESS and the tidyverse style use different comment markers.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x C-;` runs `comment-line` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Lines | with an active region, `comment-line` works on each line of the region; without one, on the current line, and then the point goes to the indentation of the next line | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Toggle | `comment-or-uncomment-region` uncomments when the lines hold only comments, and comments them otherwise | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| ESS marker | `comment-start` is `#` and `comment-add` is 1, so a region comment in ESS starts with `##` | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-s-lang.el> |
| Tidyverse marker | each line of a comment starts with `#` and one space | <https://style.tidyverse.org/syntax.html#comments> |

## Decision

- `C-x C-;` runs `comment-line` as in Emacs.
- When each line that is not blank starts with `#` after its indentation, the command removes
  one `#` and one space after it from each such line. Otherwise it puts `# ` into each line
  that is not blank, at the smallest indentation of these lines. Blank lines do not change.
- The marker is `# `, as in the tidyverse style and in RStudio, not the `## ` of ESS. This
  agrees with the indentation offset of 2 (ADR 0036).
- The change is one edit, so one undo removes it. A directory buffer gives `Buffer is
  read-only`.

## Consequences

- All modes use `#`. A mode without `#` comments needs its own marker later.
- `M-;` (`comment-dwim`) and comments at the end of a line are not there yet.
- The code is in `radium-ui`, so Verus does not check it. The tests check it.

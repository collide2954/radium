# 0044 Comment what I mean

## Context

Emacs users press `M-;` more than any other comment key. The command `comment-dwim` does a
different job for each state of the line and the region.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-;` runs `comment-dwim` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Active region | `comment-or-uncomment-region`: it uncomments a region of comments and comments all other regions | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Blank line | it indents the line for the mode and inserts the comment marker | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Other line | `comment-indent` moves the comment of the line to `comment-column`, or inserts a comment there, and puts the point after the marker | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Column | `comment-column` is 32 by default; a comment after long code gets one space | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| Comment lines | a comment on its own line gets the indentation of the mode (`comment-indent-default` gives no column) | <https://github.com/emacs-mirror/emacs/blob/master/lisp/newcomment.el> |
| ESS | `ess-indent-with-fancy-comments` puts `#` at `comment-column`, `##` at the code and `###` at column 0 | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |

## Decision

- `M-;` with an active region does the same as `C-x C-;` on the lines of the region (ADR 0041).
- On a blank line, `M-;` indents the line by the R rules in R code and inserts `# `. Outside R
  code, it keeps the blanks.
- On a line with code, `M-;` puts the comment at column 32, or one space after the code when
  the code is longer. It inserts `# ` when the line has no comment. The point goes after the
  `#` characters and the spaces that follow them.
- On a comment line, `M-;` indents the line by the R rules in R code.
- In R code, the R lexer finds the comment, so a `#` in a string is not a comment. Outside R
  code, the first `#` of the line starts the comment.
- Each `M-;` is one change, so one undo removes it.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- radium does not use the fancy comments of ESS. A `#` comment on its own line gets the code
  indentation, as in the tidyverse style.
- There is no prefix argument, so `C-u M-;` does not kill comments yet.
- The column is fixed at 32. There is no `comment-set-column` yet.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved R lexer. The tests
  check it.

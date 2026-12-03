# 0054 Move over top-level expressions

## Context

An R script is a list of top-level expressions: calls such as `library(stats)`, assignments and
function definitions. Emacs moves over the top-level forms of a buffer with `C-M-a` and
`C-M-e`. ESS changes these keys in R buffers so that they stop only at function definitions.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `C-M-a` and `C-M-<home>` run `beginning-of-defun`; `C-M-e` and `C-M-<end>` run `end-of-defun` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Back | with no earlier defun, the point goes to the start of the buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| Forward | after the end, skip spaces and tabs; at a comment or a line end, go to the next line | <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| Mark | `C-M-h` runs `mark-defun`: the point goes to the start with the comment lines above and the blank lines before them, and the mark goes to the end | <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| ESS | `ess-r-beginning-of-defun` and `ess-r-end-of-defun` find top-level functions | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-r-mode.el> |
| Parser | the lossless tree of `radium-syntax` has the top-level nodes in the file node | ADR 0011 |

## Decision

- `radium-syntax` gets `top_level_spans`. It reads the tree and gives the span of each
  top-level expression from its first token to its last token. Blanks, line ends, comments and
  `;` are not in a span. Verus proves that the scan stops and that each span starts at or
  before its end.
- `C-M-a` and `C-M-<home>` go to the start of the nearest top-level expression before the
  point, or to the start of the R code.
- `C-M-e` and `C-M-<end>` go to the end of the next top-level expression after the point, then
  skip blanks, then go to the next line at a comment or a line end, as in Emacs.
- `C-M-h` marks the top-level expression that holds or follows the point, as in Emacs. The
  region also holds the comment lines directly above it, for example roxygen comments, and the
  blank lines before them. The region is active. After the last expression, the key does
  nothing.
- The keys stop at each top-level expression, not only at function definitions as in ESS. In
  an R script, each call and each assignment is a unit that a user reads, moves and later sends
  to R.
- In R cells of Markdown and Quarto buffers, the keys use the code of the cell. Outside R code,
  the keys do nothing.

## Consequences

- The keys do not set the mark as Emacs does on the first press.
- There is no prefix argument. A second `C-M-h` does not add the next expression yet.
- The motion code is in `radium-ui`, so Verus does not check it. The tests check it.

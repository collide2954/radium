# 0036 Indent R code

## Context

`TAB` runs `indent-for-tab-command` in Emacs. In an R buffer it must put the line at the
correct indentation. A new line must also start at the correct indentation, as with
`electric-indent-mode`, which is on by default in Emacs. Two R styles are common.

| Fact | Value | Source |
| --- | --- | --- |
| ESS default | `ess-style` is `RRR`: an offset of 4 | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |
| ESS RStudio style | the offset is the default value 2; arguments after a line break go 2 past the line | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |
| ESS arguments | `ess-offset-arguments` is `open-delim`: arguments on the line of the `(` align after it | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |
| ESS continuation | `ess-offset-continued` is `straight`: a line after an operator goes one offset in | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |
| tidyverse style | "The contents should be indented by two spaces." | <https://style.tidyverse.org/syntax.html> |
| Region | `C-M-\` runs `indent-region`: it indents each line that starts in the region | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Electric indent | a newline reindents the old line, removes its trailing blanks and indents the new line | <https://github.com/emacs-mirror/emacs/blob/master/lisp/electric.el> |

## Decision

- A new crate `radium-indent` computes the indentation of an R line from the tokens of the R
  lexer before the line. Verus checks the crate: the code stops and does not overflow or panic.
- The offset is 2, as in the RStudio style of ESS and the tidyverse style. The ESS default of 4
  is the alternative for the owner to choose.
- The rules:
  - A line in braces goes one offset past the start of the statement that opened the brace.
  - A line in `(`, `[` or `[[` aligns with the first argument after the delimiter. When a line
    break follows the delimiter, the line goes one offset past the line of the delimiter.
  - A line that starts with a closing delimiter goes back to the base of the delimiter.
  - A line after an operator, for example `+`, `<-` or `|>`, goes one offset past the start of
    its statement. The same is true after `else`, `repeat` and the closing `)` of `if`, `for`,
    `while` and `function`, as for a body without braces in ESS.
  - A line that starts inside a string keeps its indentation.
- The rules read the real indentation of earlier lines, as ESS does.
- In R buffers, `RET` reindents the old line, removes its trailing blanks and indents the new
  line. `}` reindents its line. Each of the two keys makes one change of the buffer, so one
  undo removes the key and its indentation. `TAB` reindents the line; when the point is in the
  indentation, it goes to the end of the indentation.
- In R cells and R code blocks of Markdown and Quarto buffers, `TAB`, `RET` and `}` work as
  in R buffers. The rules read only the lines of the cell. `r_code_span` in `radium-mode` finds
  the cell around the point with the blocks of `radium-markdown`. Verus proves that the span
  contains the offset and has char boundaries at both ends.
- In other places, `TAB` inserts spaces up to the next multiple of 2.
- `C-M-\` indents each line that starts in the region with the same rules, from the first line
  to the last. A region that ends at a line start does not change that line. The point and the
  mark stay with their text, and the region becomes inactive. Lines outside R code do not
  change.

## Consequences

- The proofs do not show that the rules are correct. The tests check them.
- On the fence lines and in prose of a Markdown buffer, `TAB` inserts spaces.

# 0026 Find code cells by fence lines

## Context

Milestone 1 asks for a Markdown and Quarto view with highlighted R code. R Markdown and Quarto
files hold R code in fenced blocks. Milestone 5 runs these blocks. radium must find the blocks
and know which blocks are R and which blocks run.

| Fact | Value | Source |
| --- | --- | --- |
| CommonMark fences | three or more backticks or tildes, indented by at most three spaces; the closing fence uses the same character and is at least as long; no backtick in the info string of a backtick fence; an unclosed block ends at the end of the document | <https://spec.commonmark.org/0.31.2/#fenced-code-blocks> |
| knitr Markdown chunk | `^[\t >]*```+\s*\{([a-zA-Z0-9_]+( *[ ,].*)?)\}\s*$`; `{.class}` is not a chunk | <https://rdrr.io/cran/knitr/src/R/pattern.R>, <https://search.r-project.org/CRAN/refmans/knitr/html/knit_patterns.html> |
| Quarto documentation blocks | two braces, for example `{{r}}`, show a block that does not run | <https://quarto.org/docs/computations/execution-options> |

## Decision

- The crate `radium-markdown` splits a document into blocks of whole lines: prose, fence lines,
  code and cells.
- A cell is a fenced block with one brace and an engine name, for example `{r}` or
  `{r label, echo=FALSE}`. A cell can run.
- Other fenced blocks are code: `r`, `{.r}`, `{{r}}` and blocks without an info string. Code
  does not run, but radium highlights R code in it.
- The fences follow CommonMark. A closing fence must be at least as long as the opening fence.
- Verus proves the same three properties as for the lexers: the blocks cover the text, each block
  has one byte or more, and each block ends at a char boundary.

## Consequences

- The view can give each R block to the R lexer and the parser without a copy of the text.
- knitr also finds chunks in block quotes and after tabs, and it closes a chunk with any fence of
  three backticks. radium does not do this yet.
- Inline R code, for example `` `r 1 + 1` ``, and the cell options in `#|` lines come later.

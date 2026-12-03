# 0060 Fill paragraphs

## Context

Long comments and roxygen blocks in R files must wrap at a fixed column. Prose in R Markdown,
Quarto and text files must wrap too. Emacs fills a paragraph with `M-q`. ESS changes the fill
in R buffers: it fills comments as in Emacs, and in roxygen blocks it fills each field alone.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `M-q` runs `fill-paragraph` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Column | `fill-column` is 70 by default | <https://github.com/emacs-mirror/emacs/blob/master/src/buffer.c> |
| ESS comments | outside roxygen, a comment fills with the normal fill of Emacs | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-roxy.el> |
| ESS roxygen | a field starts at a line with `@`; the fill does not join fields | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-roxy.el> |
| ESS code | in code, ESS can fill the arguments of calls | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-roxy.el> |

## Decision

- `M-q` fills at column 70.
- In R code, on a comment line, the paragraph is the run of comment lines with the same indent
  and the same marker (`#`, `##` or `#'`) and with text. A comment line with no text ends the
  paragraph. In a roxygen block, a line that starts with `@` starts a new paragraph.
- Each filled comment line gets the indent, the marker and one space of the first line.
- In text buffers and in the prose of Markdown buffers, the paragraph is the run of lines with
  text. Headings and fence lines are not part of a paragraph. Each line gets the indent of the
  first line.
- The fill joins the words with one space and breaks a line before a word that goes past
  column 70. A word longer than the line stays whole.
- The point stays on its character in its word. The fill is one change.
- In R code that is not a comment, and in directory buffers, `M-q` does nothing.

## Consequences

- There is no fill of call arguments as in ESS, no `fill-prefix` setting and no
  `set-fill-column` yet.
- Markdown list items fill as plain prose.
- The code is in `radium-ui`, so Verus does not check it. The tests check it.

# 0053 Count words and show the position

## Context

Emacs users count the lines, words and characters of a region with `M-=`. They see the code
of the character after the point and the position of the point with `C-x =`. These commands
help in R scripts, R Markdown documents and Quarto documents.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `M-=` runs `count-words-region` and `C-x =` runs `what-cursor-position` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Region count | the region with or without the active state; with no mark, an error | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| `count-words` | the active region, or else the whole buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Message in Emacs 28 | `%s has %d line%s, %d word%s, and %d character%s.` | <https://github.com/emacs-mirror/emacs/blob/emacs-28.2/lisp/simple.el> |
| Message in Emacs 29 and later | the same with a count of sentences | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Sentences | `count-sentences` uses `forward-sentence` and the paragraph rules | <https://github.com/emacs-mirror/emacs/blob/master/lisp/textmodes/paragraphs.el> |
| Position | `Char: %s %s point=%d of %d (%d%%) column=%d`, and at the end `point=%d of %d (EOB) column=%d` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Percent | `round` of `100 * (point - 1) / size`, with ties to the even number | <https://github.com/emacs-mirror/emacs/blob/master/src/floatfns.c> |
| Line | `what-line` shows `Line %d` when the buffer is not narrowed | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |

## Decision

- `M-=` counts the text between the mark and the point. With no mark, it shows
  `The mark is not set now, so there is no region`.
- `M-x count-words` counts the active region, or the whole buffer.
- The message has the form of Emacs 28, with no count of sentences. A line is a line feed, and
  a last line with no line feed. A word is a run of word characters, as in `M-f`. A character
  is a Unicode scalar value.
- `C-x =` shows the character after the point with its code in decimal, octal and hex, the
  position in characters from 1, the percent and the column. A control character has its key
  name, for example `C-j` or `TAB`. A character that is not ASCII adds `file ...`, because
  UTF-8 encodes it in more than one byte.
- `M-x what-line` shows `Line N` for the line of the point. It has no key, as in Emacs.

## Consequences

- There is no count of sentences, because radium has no sentence motion yet.
- There is no prefix argument, so `C-u M-=` and `C-u C-x =` do not exist.
- The code is in `radium-ui`, so Verus does not check it. The tests check it.

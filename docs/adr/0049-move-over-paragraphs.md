# 0049 Move over paragraphs

## Context

Users of R put blank lines between the steps of a script. Emacs moves over such blocks with the
paragraph keys.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `M-}` and `C-<down>` run `forward-paragraph`; `M-{` and `C-<up>` run `backward-paragraph` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Separator | `paragraph-separate` is `[ \t\f]*$`: a line of only blanks separates paragraphs | <https://github.com/emacs-mirror/emacs/blob/master/lisp/textmodes/paragraphs.el> |
| End | a paragraph end is the start of the first line after the paragraph, or the end of the buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/textmodes/paragraphs.el> |

## Decision

- A blank line has only spaces and tabs.
- `M-}` and `C-<down>` go over blank lines, then over the lines of the paragraph, to the start
  of the next blank line. With no blank line after the paragraph, the point goes to the end of
  the buffer.
- `M-{` and `C-<up>` go back in the same way to the start of the blank line before the
  paragraph, or to the start of the buffer.
- The rule is the same in all modes.

## Consequences

- A form feed does not separate paragraphs, and there is no `paragraph-start` for each mode.
- In R, a function with blank lines in its body has more than one paragraph.
- There is no prefix argument and no `M-h` yet.
- Verus proves that the scans stop and that the text and the mark do not change. It does not
  prove where the point goes. The tests check this.

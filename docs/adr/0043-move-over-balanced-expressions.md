# 0043 Move over balanced expressions

## Context

Emacs moves over a balanced expression with `C-M-f` and `C-M-b`. In R code, a balanced
expression is a name, a number, a string or a group in parentheses, braces or brackets.

| Fact | Value | Source |
| --- | --- | --- |
| Keys | `C-M-f` and `C-M-<right>` run `forward-sexp`; `C-M-b` and `C-M-<left>` run `backward-sexp` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Mark | `C-M-SPC` and `C-M-@` run `mark-sexp`; with an active region it marks the next expression after the mark | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| Kill | `C-M-k` runs `kill-sexp`; a kill after a kill joins the same entry of the kill ring | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> (`kill-region`) |
| Groups | `C-M-u` and `C-M-<up>` run `backward-up-list`; `C-M-d` and `C-M-<down>` run `down-list`; `up-list` goes to the start of a string that holds the point | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el>, <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| Command | `forward-sexp` moves across one balanced expression and signals `scan-error` when it cannot | <https://github.com/emacs-mirror/emacs/blob/master/lisp/emacs-lisp/lisp.el> |
| Errors | `scan-lists` gives `Containing expression ends prematurely` at a close of the group that holds the point, and `Unbalanced parentheses` at the end of the text inside a group | <https://github.com/emacs-mirror/emacs/blob/master/src/syntax.c> |
| R syntax | ESS gives `` ` `` and `%` string syntax, and `.`, `_`, `$`, `@` and `:` symbol syntax in R code | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-r-mode.el> |

## Decision

- `radium-syntax` has `forward_expression` and `backward_expression`. They use the tokens of
  the proved R lexer, not a syntax table.
- An atom is a token that is not blank space, a line end, a comment, an operator, a comma, a
  semicolon or an unknown byte. Names, numbers, strings and names in backticks are atoms.
  An operator such as `%in%` is not an atom, so the motion goes across it to the next atom.
- `(`, `{`, `[` and `[[` open a group. `)`, `}` and `]` close a group. The motion goes to the
  end of the group that starts first after the point.
- A close of the group that holds the point gives `Containing expression ends prematurely`.
  The end of the text inside a group gives `Unbalanced parentheses`. The point does not move.
- `C-M-SPC` and `C-M-@` set the mark at the end of the next expression and keep the point.
  With an active region, the scan starts at the mark, so each press marks one more expression.
- `C-M-k` kills from the point to the end of the next expression. The dispatcher keeps its last
  command when a key runs a command of the window. The window forgets that command before each
  of its commands, except `kill-sexp`, which gives its kill to the dispatcher. Thus `C-M-k`
  joins its kill with a kill just before it, and a kill after `C-M-k` joins it too.
- `C-M-u` goes to the start of the group that holds the point, or to the start of the string
  that holds the point. At the top level it gives `Unbalanced parentheses`.
- `C-M-d` goes into the next group, after its opening character. A close before the next group
  gives `Containing expression ends prematurely`. With no next group, the point goes to the end
  of the R code, as in Emacs.
- The motion uses the R code span: the whole buffer in R mode, and the R cell or R code block
  in Markdown. Outside R code, `C-M-f` and `C-M-b` move over words, and `C-M-u` and `C-M-d`
  do nothing.

## Consequences

- The motion inside a string or a comment goes to the end of that token. Emacs moves over the
  words of a comment.
- `$`, `@` and `::` are operators in the lexer, so `df$x` is two expressions. ESS gives these
  characters symbol syntax, so Emacs moves over `df$x` at once.
- There is no count argument, no `C-M-n`, no `C-M-p` and no `C-M-<backspace>` yet.
- Verus proves that the result stays in the text and that the scan stops. It does not prove
  that the result is the end of a balanced expression. The tests check this.

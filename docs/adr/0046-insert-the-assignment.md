# 0046 Insert the assignment and the pipe

## Context

R code uses `<-` for assignment and `|>` for pipes many times in each file. ESS and RStudio
give keys that type these operators with spaces around them.

| Fact | Value | Source |
| --- | --- | --- |
| ESS command | `ess-insert-assign` inserts the first element of `ess-assign-list`, `" <- "`, after it deletes the blanks around the point | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-s-lang.el>, <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el> |
| ESS repeat | when the text before the point is `" <- "`, a second press replaces it with the typed character | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-s-lang.el> |
| ESS strings | in a string or a comment, the command inserts the typed character | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-s-lang.el> |
| ESS key | ESS 18.10 removed the default key (`ess-smart-S-assign-key` is obsolete); `C-c C-=` runs `ess-cycle-assign` | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-custom.el>, <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-r-mode.el> |
| RStudio key | `Alt+-` inserts the assignment operator | <https://docs.posit.co/ide/user/ide/reference/shortcuts.html> (`Alt+-`, `Option+-` on macOS) |
| RStudio pipe | `Ctrl+Shift+M` inserts the pipe operator | <https://docs.posit.co/ide/user/ide/reference/shortcuts.html> |
| Tidyverse pipe | use the base pipe `\|>`, not `%>%`; `\|>` always has a space before it | <https://style.tidyverse.org/pipes.html> |
| Emacs key | `M--` is `negative-argument` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |

## Decision

- `M--` runs `insert-assign`. In R code, it deletes the blanks around the point and inserts
  `" <- "`. The point goes after it.
- When the text before the point is `" <- "`, `M--` replaces it with `-`.
- In a string, in a comment and outside R code, `M--` inserts `-`.
- `C-M` (Ctrl+Shift+M) runs `insert-pipe` in the same way with `" |> "`. A second press removes
  the pipe. In a string, in a comment and outside R code, it does nothing. The window gives
  Ctrl+Shift+M as Control with a capital M, so the key is `C-M` and not `C-S-m`.
- Each press is one change, so one undo removes it.
- A directory buffer gives `Buffer is read-only`.

## Consequences

- `M--` is not `negative-argument`, because radium has no prefix arguments. The key is the key
  of RStudio, so users who come from RStudio know it.
- There is no cycle through `<<-`, `=`, `->` and `->>` yet, and no option for `%>%`.
- The code is in `radium-ui`, so Verus does not check it. It uses the proved R lexer. The tests
  check it.

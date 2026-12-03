# 0034 Search incrementally

## Context

Incremental search is the main way to move in Emacs. `C-s` and `C-r` are in the default keymap
(ADR 0019), but no command was behind them. The search must find each match as the user types
and must be easy to prove, because it has no input and no output.

| Fact | Value | Source |
| --- | --- | --- |
| Prompt | `I-search: `, with the parts `failing `, `wrapped ` and ` backward`; the first letter is upper case | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> (`isearch-message-prefix`) |
| `C-g` | on a match, quit and go back to the start; on a failing search, remove characters until the search finds a match | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> (`isearch-abort`) |
| `C-s` again | search for the next match; on a failing search, wrap to the start of the buffer; with no string, use the last search string | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> (`isearch-repeat`) |
| Direction change | `isearch-repeat-on-direction-change` is nil, so the first `C-r` after `C-s` goes to the other end of the same match | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> |
| Case | `search-upper-case`: an upper-case letter in the string makes the search case-sensitive | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> |
| Other keys | `search-exit-option` is t: other control and meta keys end the search and then run | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> |
| Mark | when the point moved, the search pushes the mark at the start and shows `Mark saved where search started` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> (`isearch-done`) |

## Decision

- A new crate `radium-search` holds the byte matcher, the search functions and the search
  state. `radium-completion` uses the same byte matcher, so the matcher exists only one time.
- `find_forward` gives the first match at or after an offset. `find_backward` gives the last
  match that ends at or before a limit. Verus proves that the result is a match and that no
  match comes before it in the search direction, and that no match exists when the result is
  empty.
- The search state is a stack of steps, as `isearch-cmds` in Emacs. Each step keeps the
  length of the search string, the point, the other end of the match, the direction and the
  failing and wrapped flags. `DEL` goes back one step. Verus proves that each new step that
  shows a match shows a true match of the search string in the text.
- The search uses smart case as the completion matcher (ADR 0025): a string without upper-case
  ASCII letters ignores the case of ASCII letters.
- The keys are the Emacs keys: characters extend the string, `C-s` and `C-r` repeat or turn
  around, `DEL` goes back, `RET` ends, `C-g` quits, other keys end the search and then run.
- The echo area shows the prompt. The current match has the match color.

## Consequences

- The other matches in the window get the lazy highlight at once, without the delay of Emacs.
  `find_all` finds them; its proof shows that each result is a match, but not that no match is
  missing.
- The prompt does not show `overwrapped`, `case-sensitive` or `pending` yet.
- The search does not know regular expressions, `M-e`, `C-w` or the search ring. Only the
  last search string is kept.
- Case folding is only for ASCII letters.

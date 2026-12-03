# 0040 Undo typed text in groups

## Context

Each edit made one undo step. After the user typed a word, `C-/` removed one character at a
time. Emacs removes typed text in groups.

| Fact | Value | Source |
| --- | --- | --- |
| Group size | `amalgamating-undo-limit` is 20 | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Rule | `undo-auto-amalgamate` removes the undo boundary when the command is the same as the last command and the count is less than the limit | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Callers | `self-insert-command` and `delete-char` call `undo-auto-amalgamate` | <https://github.com/emacs-mirror/emacs/blob/master/src/cmds.c> |
| Concatenation | the UTF-8 encoding of two joined character sequences is the join of the two encodings (`encode_utf8_concat`) | <https://github.com/verus-lang/verus/blob/main/source/vstd/utf8.rs> |

## Decision

- `Document::join_last` joins the last undo state with the state before it. It does this only
  when the last state is the newest state and its parent is the state before it, and in one of
  three cases:
  - The last state removes no text and inserts at the end of the text that the state before
    it inserted.
  - Both states only remove text, and the last state removes the text directly before the
    text that the state before it removed (`DEL` again).
  - Both states only remove text at the same offset (`C-d` again).
  The text does not change. After the join, one undo goes back to the text before both states.
- Verus proves that the history stays correct after a join: each state still changes its
  parent text into its own text, and each redo link still points to a child.
- The dispatcher joins a typed character with the typed characters directly before it, a
  `delete-char` with the `delete-char` commands directly before it and a
  `delete-backward-char` with the `delete-backward-char` commands directly before it. A group
  has 20 changes at most. Each other command starts a new group.

## Consequences

- Electric `RET` and `}` are their own undo steps, because they do not go through the
  dispatcher as typed characters.

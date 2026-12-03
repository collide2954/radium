# Verification

This document tells what the Verus proofs of radium show. It also names each hole: code or an
assumption that has no proof. The documents never say that radium as a whole is verified.

## Proofs

`cargo xtask verus` runs these proofs. The pre-push hook and CI run them too.

### `radium-text`

The proofs use the UTF-8 model of `vstd`. In this model, the bytes of a Rust `str` are the
UTF-8 encoding of its characters.

| Function | What the proof shows |
| --- | --- |
| `Rope::from_text`, `Rope::to_text` | The rope keeps the bytes of the text. `to_text` gives back the same bytes. |
| Rope invariant | Each chunk has 1 to 1024 bytes. The cached length is the sum of the chunk lengths. The bytes of the rope are valid UTF-8. |
| `Rope::replace` | If the span is in the text and both ends are char boundaries, the new bytes are the bytes before the span, then the new text, then the bytes after the span. Each error leaves the rope unchanged, and the error names the failed condition. |
| `Rope::slice` | The result is the bytes of the span. Both ends of the span are char boundaries. |
| `Rope::is_char_boundary` | The result agrees with the char boundaries of the UTF-8 model. |
| `Rope::last_line`, `Rope::line_of` | The result is the number of line feeds before the offset. |
| `Rope::line_start` | The result is 0 or the offset after a line feed, and the number of line feeds before it is the line. If the result is `None`, the text has fewer line feeds than the line. |
| `Rope::column_of` | The result is the number of characters from the start of the line to the offset. The result is `None` only if the offset is not a char boundary. |
| `Rope::offset_of_column` | The result is a char boundary in the line with the given column. If the result is `None`, no such offset exists. |
| `Document::edit` | The new text is the old text with the edit. After the edit, undo gives back the old text, and redo has no target. |
| `Document::undo` | Undo gives back the text of the parent state. After the undo, redo gives back the text before the undo. At the first state, undo does nothing. |
| `Document::redo` | Redo gives back the text of the most recent child state. After the redo, undo gives back the text before the redo. |
| `Document::join_last` | The text does not change. When the result is true, redo has no target. The type invariant shows that each state still changes the text of its parent into its own text after the join. The proof does not show which text one undo gives back after a join; the tests check it. |
| `Rope::byte_at` | The result is the byte at the offset. The result is `None` only if the offset is at or after the end. |
| `Rope::next_boundary` | The result is the first char boundary after the offset. No char boundary is between the offset and the result. |
| `Rope::floor_boundary` | The result is the last char boundary at or before the offset, and at or before the end. |
| `Rope::line_end` | The result is the offset of the line feed that ends the line, or the end of the text for the last line. |
| `lemma_moved_boundary` | If an edit has char boundaries at both ends, an offset that was a char boundary moves to a char boundary of the new text. A position before the edit stays. A position in the removed span moves to the start of the edit. A position after the edit moves by the change in length. |

The proofs do not show anything about speed. The rope is a flat list of chunks for now (see
`[pending_review]` in the brief).

### `radium-syntax`

| Function | What the proof shows |
| --- | --- |
| `lex` | The lengths of the tokens add up to the length of the text. Each token has one byte or more. Each token ends at a char boundary of the text. |
| `parse` | The tokens of the tree have the three properties of `lex`. The starts and the ends of the nodes balance. |
| Parser functions | Each function stops on each input. The tokens of the tree are always the tokens of the lexer up to the position of the parser, in the same order. |

The proofs do not show that the tree follows the R grammar. The tests check the shape of the tree.
A fuzz target for the lexer and the parser does not exist yet (see `[pending_review]`).

The highlighter has a proof too:

| Function | What the proof shows |
| --- | --- |
| `highlight` | The highlighter makes one run for each token of the tree, and each run has the length of its token. With the proof of `parse`, the runs cover the text exactly. |

The proofs do not show that the faces are correct. The tests check them.

The balanced expression motion and the scan of top-level expressions have a proof too:

| Function | What the proof shows |
| --- | --- |
| `forward_expression` | The scan stops and does not overflow. A result is at or before the end of the text. |
| `backward_expression` | The scan stops and does not overflow. A result is at or before the start offset. |
| `enclosing_group_start` | The scan stops and does not overflow. A result is at or before the start offset. |
| `next_group_inside` | The scan stops and does not overflow. A result is at or before the end of the text. |
| `top_level_spans` | The scan stops and does not overflow. Each span starts at or before its end. The proof does not show that each span is one top-level expression; tests check this. |

The proofs do not show that a result is the end or the start of a balanced expression, or that
the stops are correct. The tests check them.

### `radium-buffer`

| Function | What the proof shows |
| --- | --- |
| Buffer invariant | The point is always a char boundary of the text. The mark is a char boundary of the text, or there is no mark. |
| Motion commands | The text and the mark do not change. `forward_char` and `backward_char` move to the next and the previous char boundary. |
| `insert` | The new text is the old text with the inserted text at the point. The point moves to the end of the inserted text. The mark moves by the rule of `lemma_moved_boundary`. |
| `delete_char`, `delete_backward_char`, `kill_region`, `kill_line` | The text gets shorter by the removed text. The point and the mark move by the rule of `lemma_moved_boundary`. |
| `yank`, `yank_pop` | The mark goes to the start of the inserted kill. |
| `undo`, `redo` | The text is the text of the target state. The point and the mark move to the nearest char boundary at or before them. |
| `join_undo` | The text, the point, the mark and the active flag do not change. |
| `rename` | The text, the point and the mark do not change. |
| `change` | When the result is true, the text is the old text with the span replaced. When it is false, the text does not change. |
| `set_mark`, `exchange_point_and_mark`, `deactivate_mark` | `set_mark` and a successful `exchange_point_and_mark` make the mark active. `deactivate_mark` makes it inactive and does not change the text, the point or the mark. |
| `goto` | When the result is true, the point is at the offset. When it is false, the point does not change. The text and the mark do not change. |
| `copy_region` | When there is a mark, the result is the text between the point and the mark. When there is no mark, the result is `None`. The buffer does not change. |
| `mark_whole_buffer` | The point goes to the start, the mark goes to the end and the mark is active. The text does not change. |
| `forward_word`, `backward_word` | When the result is true, the point moved in that direction. The text and the mark do not change. The word rule itself is not proved. |
| `back_to_indentation`, `forward_paragraph`, `backward_paragraph` | The scans stop. The text and the mark do not change. The proof does not show where the point goes. The tests check this. |
| `delete_horizontal_space`, `just_one_space`, `open_line`, `delete_indentation`, `transpose_chars` | A result of false keeps the text. For `open_line`, a result of false keeps the whole buffer. The proofs do not show which blanks change. The tests check this. |
| `kill_word`, `backward_kill_word`, `kill_span` | When there is a result, the text is shorter by the length of the result, and the result is not empty. Otherwise the buffer does not change. |
| `KillRing` | The ring never has more kills than its limit, and the limit is 1 or more. The current kill is always a kill of the ring. `rotate` moves the current kill by the given count, modulo the number of kills. `append` and `prepend` join the text to the newest kill. |

The proofs do not show that line motion goes to the correct column. The tests check it.

### `radium-keymap`

| Function | What the proof shows |
| --- | --- |
| Keymap invariant | No key sequence of the keymap is empty. No key sequence starts with another key sequence of the keymap. |
| `Keymap::lookup` | A command result has a key sequence equal to the given keys. A prefix result has a longer key sequence that starts with the given keys. An unbound result has no key sequence that starts with the given keys. |
| `Keymap::bind` | After success, the keymap binds the keys to the command. Each error leaves the keymap unchanged, and the error names a key sequence that conflicts. |
| `Keymap::unbind` | The keymap loses exactly one binding, or it does not change. |
| `same_key` | The result is true only for equal keys. |
| `read`, `describe` | The functions stop and do not overflow. The proofs do not show that `read` gives back what `describe` writes. The tests check this for all named keys, all function keys and the modifiers. |

### `radium-command`

The proofs show only that the dispatcher stops and does not overflow. The tests check the
behavior of each command.

### `radium-toml`

| Function | What the proof shows |
| --- | --- |
| `lex` | The lengths of the tokens add up to the length of the text. Each token has one byte or more. Each token ends at a char boundary of the text. |
| `parse` | The tokens of the tree have the three properties of `lex`. The starts and the ends of the nodes balance. |
| Parser functions | Each function stops on each input. The tokens of the tree are always the tokens of the lexer up to the position of the parser, in the same order. |
| `highlight` | The highlighter makes one run for each token of the tree, and each run has the length of its token. |

The proofs do not show that the tree follows the TOML 1.1.0 grammar, and they do not show that
the faces are correct. The tests check the shape of the tree and the faces. The reader of values
and the writer do not exist yet.

### `radium-face`

The crate has the `Face` and `Run` types and the spec function `total`, the sum of the lengths
of the runs.

| Function | What the proof shows |
| --- | --- |
| `lemma_total_append` | The total of two joined lists of runs is the sum of their totals. |

### `radium-completion`

| Function | What the proof shows |
| --- | --- |
| `Pattern::new` | Each component has one byte or more and no space. A component folds case exactly when it has no ASCII upper-case letter. |
| `Pattern::matches` | The result is true exactly when each component occurs in the candidate, with case folding for the components that fold case. |
| `filter` | The result is exactly the list of the indexes of the matching candidates, in increasing order. |

The proofs do not show that the components cover all text of the input between the spaces. The
tests check this.

### `radium-markdown`

| Function | What the proof shows |
| --- | --- |
| `split` | The lengths of the blocks add up to the length of the text. Each block has one byte or more. Each block ends at a char boundary of the text. |

The proofs do not show that the blocks follow the CommonMark rules for fences. The tests check
this.

### `radium-minibuffer`

| Function | What the proof shows |
| --- | --- |
| All functions of `Minibuffer` | Each match index is an index of a candidate. When there are matches, the selection is an index of a match. When there are none, the selection is zero. |

The proofs do not show that the matches are the result of the filter for the current input. The
proof of the filter in `radium-completion` shows that the filter is exact, and the tests check
the minibuffer.

### `radium-mode`

| Function | What the proof shows |
| --- | --- |
| `highlight` | For each mode, the lengths of the runs add up to the length of the text in bytes. |
| `mode_of` | The function stops and does not overflow. The proof does not show which mode a name gets. The tests check this. |
| `r_code_span` | A result contains the offset, ends at or before the end of the text and has char boundaries at both ends. The proof does not show that the span is an R cell. The tests check this. |

The proof of `highlight` trusts the contract of `piece`: the slice of the text from `start` to
`end` has exactly the bytes from `start` to `end`. `vstd` has no postcondition for the `str`
slice operator.

### `radium-window`

| Function | What the proof shows |
| --- | --- |
| `Window::new` and `Window::resize` | The window has one row or more. |
| `Window::follow` | The line is in the window after the call. When the line was in the window before, the window does not change. |
| `Window::place` | The line is in the window after the call, at each place. |
| `Window::scroll_forward` and `Window::scroll_backward` | A scroll that moves changes the top in the correct direction, and the top stays before the line count. A scroll that does not move does not change the window. |
| `Window::nearest` | The result is a line in the window. A line in the window gives itself. |

### `radium-indent`

| Function | What the proof shows |
| --- | --- |
| `indentation` | The function stops and does not overflow or index out of bounds. |

The proof does not show that the result follows the indentation rules of ADR 0036. The tests
check this.

### `radium-search`

| Function | What the proof shows |
| --- | --- |
| `find` | The result is true exactly when the part occurs in the text, with case folding when asked. `radium-completion` uses this function. |
| `insensitive` | The result is true exactly when the string has no ASCII upper-case letter. |
| `find_forward` | A result is a match at or after the start offset, and no match is between the start offset and the result. No result means that no match starts at or after the start offset. |
| `find_backward` | A result is a match that ends at or before the limit, and no later match ends at or before the limit. No result means that no match ends at or before the limit. |
| `find_all` | Each result is a match that starts at or after the start offset and ends at or before the end offset. The proof does not show that the list has all matches. The tests check this. |
| `Isearch::add` | When the new step shows a match, the match is a true match of the search string in the given text, with smart case, and the point is at the correct end of the match. |
| `Isearch::repeat` | The same as `add`, when the step changes and the search string is not empty. |
| `Isearch::back` | The call goes back one step exactly when there is an earlier step. |

The proofs do not show that the steps follow the order of the Emacs keys. The tests check this.
The proofs take the text as an argument; when the text changes during a search, an earlier step
can point to an old match. The text does not change during a search.

### Plan

| Part | Crate | Property to prove |
| --- | --- | --- |
| UTF-16 positions | `radium-text` | Each conversion between offsets and UTF-16 positions is correct. |
| Protocol codec | `radium-protocol` | The reader gives back each message that the writer writes. |
| TOML values | `radium-toml` | The reader gives back each value that the writer writes. |
| Analysis | `radium-query` | To be specified with the first analysis. |
| Formatter | `radium-format` | To be specified with the first formatter rules. |

## Holes

| Hole | Reason |
| --- | --- |
| Iced views and the window system | Verus cannot analyze the toolkit. |
| `radium-ui` layout, key translation, string table, visits, search keys, pointer cells, goto-line, electric indentation, the directory buffer, `comment-line`, `comment-dwim`, `insert-assign`, `insert-pipe`, the word case keys, `zap-to-char`, `describe-key-briefly`, `count-words-region`, `what-cursor-position`, `what-line`, `beginning-of-defun`, `end-of-defun`, `mark-defun`, `kill-whole-line`, `delete-blank-lines`, `delete-trailing-whitespace`, `transpose-words`, `transpose-lines`, `goto-char`, `indent-region`, `quoted-insert`, `fill-paragraph`, `revert-buffer`, `sort-lines`, `reverse-region`, `insert-file`, `read-only-mode`, `mark-word`, `mark-paragraph`, the region case commands, `delete-duplicate-lines`, `untabify`, `query-replace` and the balanced expression keys | The code is pure, but it is in the crate that uses Iced, and Verus does not check this crate. Tests check it. The layout can move to a proved crate later. |
| `radium-env` and rattler | Network, files and a large dependency tree. |
| `radium-r-sys` and the kernel | The R frontend API and R itself are C code. |
| Files and processes | Input and output. `radium-files` reads and writes files. `radium-project` finds the project root and lists its files through the file system trait. Tests check both with a temporary folder and with files in memory. |
| `xtask` | The project tools are not part of radium. Tests and the coverage gate check the library of `xtask`. |
| `radium-mode` `piece` | The proof trusts the contract of one `str` slice. See `radium-mode`. |
| `vstd` specifications of the standard library | The proofs trust the specifications of `vstd` for `Vec`, `String` and `str`. |
| Verus and Z3 | The proofs trust the Verus tool and the Z3 solver. |

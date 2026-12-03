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

### Plan

| Part | Crate | Property to prove |
| --- | --- | --- |
| UTF-16 positions | `radium-text` | Each conversion between offsets and UTF-16 positions is correct. |
| Protocol codec | `radium-protocol` | The reader gives back each message that the writer writes. |
| TOML | `radium-toml` | The reader gives back each value that the writer writes. An unchanged document prints back byte for byte. |
| Analysis | `radium-query` | To be specified with the first analysis. |
| Formatter | `radium-format` | To be specified with the first formatter rules. |

## Holes

| Hole | Reason |
| --- | --- |
| Iced views and the window system | Verus cannot analyze the toolkit. |
| `radium-env` and rattler | Network, files and a large dependency tree. |
| `radium-r-sys` and the kernel | The R frontend API and R itself are C code. |
| Files and processes | Input and output. |
| `xtask` | The project tools are not part of radium. Tests and the coverage gate check the library of `xtask`. |
| `vstd` specifications of the standard library | The proofs trust the specifications of `vstd` for `Vec`, `String` and `str`. |
| Verus and Z3 | The proofs trust the Verus tool and the Z3 solver. |

# Verification

This document tells what the Verus proofs of radium show. It also names each hole: code or an
assumption that has no proof. The documents never say that radium as a whole is verified.

## Proofs

No crate has a proof yet. The plan in ADR 0003 gives proofs to these parts:

| Part | Crate | Property to prove |
| --- | --- | --- |
| Rope | `radium-text` | Each edit gives the expected text. Each position conversion is correct. Chunks stay valid UTF-8. |
| History | `radium-text` | Undo gives back the earlier text. |
| Protocol codec | `radium-protocol` | The reader gives back each message that the writer writes. |
| TOML | `radium-toml` | The reader gives back each value that the writer writes. An unchanged document prints back byte for byte. |
| R lexer and parser | `radium-syntax` | The syntax tree prints back to the same text. |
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

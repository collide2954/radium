# 0024 Read TOML 1.1.0 with small tokens

## Context

ADR 0019 puts the settings and the keymaps in TOML, and the brief asks for an own lossless TOML
reader and writer with proofs. pixi manifests are TOML too. The TOML grammar depends on the
context: `1979-05-27` is a date after `=` but a key before `=`, and `3.14` is a float in a value
but two keys in a dotted key.

| Fact | Value | Source |
| --- | --- | --- |
| Newest TOML version | 1.1.0, December 2025 | <https://toml.io/en/v1.1.0>, <https://github.com/toml-lang/toml/releases> |
| Changes in 1.1.0 | inline tables over many lines with a trailing comma, the escapes `\e` and `\xHH`, seconds are optional in times | <https://toml.io/en/v1.1.0> |
| Bare keys | only `A-Za-z0-9_-`, also in 1.1.0 | `toml.md` of the 1.1.0 tag, section Keys |
| Line ends | LF or CRLF | `toml.abnf` of the 1.1.0 tag |

## Decision

- radium reads TOML 1.1.0. A file in TOML 1.0.0 is also valid TOML 1.1.0.
- The lexer does not know the context. It makes small tokens: runs of bare characters, the four
  kinds of strings, punctuation, comments, whitespace and line feeds. The parser joins the tokens
  of numbers, dates, times and dotted keys.
- The lexer does not stop at errors. A string without its closing quote ends at the line end, or
  at the end of the text for a multi-line string. Other bytes become unknown tokens.
- Verus proves the same three properties as for the R lexer: the tokens cover the text, each token
  has one byte or more, and each token ends at a char boundary.

## Consequences

- The lexer stays small, and its proof is the same as the proof of the R lexer.
- The parser must check that the tokens of a value touch, for example in `1.5` and in
  `07:32:00`.
- The highlighter needs the tree to give faces to bare tokens, because only the tree knows if a
  bare token is a key or a value.

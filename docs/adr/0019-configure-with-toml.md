# 0019 Configure with TOML now and choose an extension language later

## Context

Emacs is extended in Lisp. The choice of an extension language for radium is large: R, Ox, or a
new language. The first milestones need settings and key bindings, not scripts.

## Decision

- All commands are Rust code.
- The user sets settings and key bindings in TOML files, which radium reads with `radium-toml`.
- A later milestone chooses the extension language. The command list is the interface for it.

## Consequences

- Users cannot write their own commands in v1.
- The command list must be complete and stable, so that a later language can use it.

# Radium

Radium is an integrated development environment for R in the style of Emacs. It is written in
Rust and draws its interface with [Iced](https://iced.rs). Windows, macOS and Linux get
first-class support.

Radium makes the language interface its own:

- An own kernel process loads R from a pixi environment and talks to the editor through an own
  protocol.
- An own lossless parser and an own analysis give highlighting, completion, diagnostics,
  definitions and help without a language server.
- An own formatter, linter, debugger, help viewer and graphics device.
- Native pixi support: radium reads and writes pixi workspaces and solves and installs
  environments itself.

## Status

Radium is at the start of milestone 1. The plan is in [design/brief.toml](design/brief.toml). The
reasons for the technical decisions are in [docs/adr](docs/adr/README.md).

## Contribute

Read [CLAUDE.md](CLAUDE.md). It gives the rules for all work in this repository.

## License

Radium uses the [Apache License, Version 2.0](LICENSE).

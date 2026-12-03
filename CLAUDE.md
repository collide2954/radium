# Work rules for this repository

Read these rules before you do work in this repository. All rules apply to each session.

## First steps

1. Read `design/brief.toml`. It records the decisions of the owner.
2. Read `docs/glossary.md`. It gives the approved technical names.
3. Read the ADRs in `docs/adr`. They give the reasons for the technical decisions.
4. Read `docs/verification.md`. It tells what the proofs show and which parts have no proof.
5. Do not ask again about a decision that the brief records.
6. After a clone, run `cargo xtask hooks` one time.

## Decisions and research

- Ask the owner about each decision that the brief does not record.
- Ask many questions. Use the question prompt tool. Put the recommended option first and mark it.
- Do research before each technical decision. Show a short table with sources.
- Record each new decision in `design/brief.toml` in the same session.
- Record each technical decision as an ADR in `docs/adr`. Use the next number and the sections
  Context, Decision and Consequences. Add the ADR to `docs/adr/README.md`.
- If the owner is not available, use a reasonable default. Record it in `[pending_review]`.
- Before each minor version, ask a round of questions about the details of that version.

## Agents

Do not use agents. Do not use the Agent tool or the Workflow tool. Do all work in the main session.

## Code

- Write all code in Rust. This includes tools and hook logic. Put tools in `xtask`.
- Do not write comments. This rule includes `//`, `///`, `//!`, `/* */` and `doc` attributes in
  Rust, and `#` comments in TOML. Use clear names instead. The hooks find all comments.
- Keep each file at 400 lines or less and each function at 60 lines or less.
- Keep each crate small and about one concept. Use the names in `docs/glossary.md`.
- Do not use `unsafe` code. The workspace lints forbid it. Only the `-sys` crates can use
  `unsafe`, for example `radium-r-sys`. There, put each unsafe call in a small safe function. Its
  name tells the condition that makes the call correct. Each `-sys` crate has an ADR with its rules.
- Do not use `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, `dbg` or `print` outside
  tests. Each `allow` attribute must have a `reason`.
- Remove dead code and unused dependencies at once.
- Put all interface text in the string tables. English is the only language for now.
- Use our own readers and writers for formats. Do not use serde. Only `radium-env` uses serde,
  through rattler.

## Dependencies

- Use very few dependencies. Use a dependency only when it is necessary or highly rational.
- Before you add a dependency, ask the owner.
- Record each direct dependency in `design/dependencies.toml` with its reason and its ADR. The
  pre-commit hook stops a commit that has a dependency that is not on this list.
- Crate licenses: MIT, MIT-0, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0-1.0 and MPL-2.0.
  Use MPL-2.0 crates only without changes. `cargo deny check` checks this.
- License exceptions (ADR 0006): BSL-1.0 for `clipboard-win`, `error-code` and `xxhash-rust`,
  bzip2-1.0.6 for `libbz2-rs-sys` and CDLA-Permissive-2.0 for `webpki-root-certs`. Ask the owner
  about each other license.
- Fonts: SIL Open Font License or CC0. Record each external asset with its source URL, author,
  license and SHA-256 checksum.

## Formal verification

- Verus proves all code that has no input and no output. Examples are the text model, the undo
  history, the protocol codec, the TOML reader and writer, the R lexer and parser, the analysis
  and the formatter.
- Where Verus cannot work, the code has a hole. `docs/verification.md` names each hole.
- Documents tell exactly what a proof shows. They never say that radium as a whole is verified.
- A verified crate has `verify = true` in `[package.metadata.verus]`.
- `cargo xtask verus` runs `cargo verus verify` with the pinned Verus in `.tools`.
- The pre-push hook and CI run all proofs.
- The Rust toolchain is pinned to the Verus toolchain. Change Rust only when Verus changes.

## Test-driven development

1. Write a test for the next small behavior.
2. Run the test. Make sure that it fails.
3. Write the minimum code that makes the test pass.
4. Run all tests. Make sure that they pass.
5. Commit.
6. Refactor if necessary. Run all tests. Commit.

The `master` branch must always pass all tests.

## Deterministic checks

- Each test gives the same result each time. Use the seeded generator of the test kit. Do not
  use the clock, the network or a real R in normal tests.
- Each parser and each reader has a fuzz target.
- Tests that need a real R from a pixi environment run only with `cargo xtask r-tests`.
- Tests that need the network run only with `cargo xtask network-tests`.

## Commits and pushes

- Make many small commits directly on `master`. Push after each group of 2 to 5 green commits.
- Write each commit message as one line: a Conventional Commits subject in ASD-STE100, for
  example `feat(text): add the rope`.
- Use the types `feat`, `fix`, `test`, `refactor`, `perf`, `docs`, `chore`, `build` and `ci`.
- Use lower case. Do not end the line with a period. Keep the line at 72 characters or less.
- Do not add a body. Do not add trailers. Do not add `Co-Authored-By` lines.
- Do not use `--no-verify`.
- In PowerShell, write the message to a file and use `git commit -F`.

## Hooks and gates

| Gate | When | Checks |
| --- | --- | --- |
| commit-msg | each commit | the commit message rules |
| pre-commit | each commit | rustfmt, Clippy, no comments, size limits, dependency allowlist, all tests |
| pre-push | each push | Verus proofs, coverage, `cargo deny`, `cargo machete` |
| CI | each push | `cargo xtask ci` on Windows, macOS and Linux |
| bump | each version | changelog, cargo-mutants on changed code |
| milestone | each minor version | a full cargo-mutants run, long fuzz runs |

- Coverage: 95% lines and 90% regions or more for each crate. The `-sys` crates and thin `main.rs`
  files are not in this gate.
- The Claude Code hooks in `.claude/settings.json` check each Rust file at once when you write
  it. They also stop `--no-verify`, `Co-Authored-By` and the agent tools.

## Versions

- All crates use one workspace version. The start version is 0.1.0.
- When a small feature or fix is complete, increase PATCH: `cargo xtask bump patch`.
- At each milestone, increase MINOR: `cargo xtask bump minor`.
- Before a bump, add the changes to `## [Unreleased]` in `CHANGELOG.md`.
- Before a minor or major bump, run `cargo xtask mutants X.Y.Z` with the new version. The bump
  stops if that report has missed mutants or timeouts. A patch bump tests the changed code.
- Commit the bump as `chore(release): set version X.Y.Z`. Tag the commit `vX.Y.Z`. Push the tag.
- A security advisory for a dependency gets a fix and a patch version at once.

## Platforms

- Windows, macOS and Linux get first-class support. CI builds and tests all three.
- Put platform code behind traits. Put the FFI in `-sys` crates.

## This machine

- The reference machine is a Windows laptop with an Intel UHD 620, 8 logical CPUs and 24 GB of
  memory.
- Use DirectX 12 for wgpu on Windows: set `WGPU_BACKEND=dx12`. Vulkan fails on this GPU driver.
- Other sessions build on this machine at the same time. `.cargo/config.toml` sets 4 jobs.
- The owner's work computer installs software only through scoop. Tools must not need admin rights.

## Documentation

Write all documentation in ASD-STE100 (Simplified Technical English).

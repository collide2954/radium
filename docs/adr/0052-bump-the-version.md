# 0052 Bump the version

## Context

The work rules tell each session to increase PATCH after each small feature or fix with
`cargo xtask bump patch`, and MINOR at each milestone. The bump moves the changes in
`CHANGELOG.md` to the new version. Before a minor or major bump, a mutation report of
`cargo xtask mutants X.Y.Z` must have no missed mutants and no timeouts. A patch bump tests the
changed code. The tool for these steps did not exist, and `cargo-mutants` is not in `.tools`.

| Fact | Value | Source |
| --- | --- | --- |
| Changelog | an `Unreleased` section, then `## [X.Y.Z] - YYYY-MM-DD` for each release | <https://keepachangelog.com/en/1.1.0/> |
| Versions | MAJOR.MINOR.PATCH; a bump sets the lower parts to 0 | <https://semver.org/spec/v2.0.0.html> |
| Lock file | `cargo update --workspace` updates only the workspace members | <https://doc.rust-lang.org/cargo/commands/cargo-update.html> |
| Dates | the civil date from the days since 1970 with integer steps | <https://howardhinnant.github.io/date_algorithms.html> |
| Changed code | `cargo mutants --in-diff` tests only the mutants in a diff | <https://mutants.rs/in-diff.html> |

## Decision

- `xtask::release` holds the pure steps: it reads and bumps versions, sets the version in
  `[workspace.package]` of `Cargo.toml`, and moves the `Unreleased` changes to
  `## [X.Y.Z] - YYYY-MM-DD`. It refuses a changelog with no change in `Unreleased`.
- `cargo xtask bump patch` writes `Cargo.toml` and `CHANGELOG.md` with the UTC date of the clock,
  then runs `cargo update --workspace`. It tells the commit subject and the tag. The user makes
  the commit and the tag.
- `cargo xtask bump minor` and `cargo xtask bump major` stop, because `cargo xtask mutants`
  does not exist yet.

## Consequences

- A patch bump does not run the mutation test of the changed code yet. This needs a pinned
  `cargo-mutants` in `.tools` and `cargo xtask mutants`. The owner must approve the tool.
- The tests of `xtask::release` use fixed dates. Only the command uses the clock.
- The version of radium stays 0.1.0 until the owner accepts a bump without the mutation test or
  the mutation step exists.

# 0004 Use gates, hooks and CI to keep the rules

## Context

The owner wants tools that keep the rules. R and pixi use different paths and libraries on each
system: `R.dll`, `libR.dylib` and `libR.so`. Only a build on each system finds these problems
early.

## Decision

- All tools are Rust code in `xtask`.
- The git hooks are in `.githooks`. `cargo xtask hooks` sets `core.hooksPath` to this folder.
- The commit-msg hook checks the one-line Conventional Commits rules.
- The pre-commit hook runs rustfmt, the comment scanner, the size check, the dependency
  allowlist, Clippy and all tests. It stops at the first failure.
- The pre-push hook runs the Verus proofs, the coverage gate, `cargo deny check` and
  `cargo machete`.
- GitHub Actions runs `cargo xtask ci` on Windows, macOS and Linux for each push. It runs the same
  checks as the hooks.
- The Claude Code hooks in `.claude/settings.json` run `cargo xtask claude-file` after each edit,
  `cargo xtask claude-command` before each shell command and `cargo xtask claude-agents` before
  each agent tool.
- The Claude Code settings set an empty commit and pull request attribution.

## Consequences

- `master` always passes the gates.
- CI needs Verus, cargo-deny, cargo-machete and cargo-llvm-cov on each system.
- When a new rule comes, add a check to `xtask` with tests first.

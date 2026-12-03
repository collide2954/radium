# 0013 Keep full pixi compatibility and take R only from pixi

## Context

Users also use the pixi CLI on the same projects. The Emacs configuration of the owner finds
`pixi.toml`, or `pyproject.toml` with `[tool.pixi.workspace]`, and it refuses an environment
whose platform is not the platform of the computer. pixi_manifest, the manifest reader of pixi,
is not on crates.io.

## Decision

- radium reads and writes `pixi.toml`, `pyproject.toml` with `[tool.pixi]` and `pixi.lock` in the
  formats that pixi accepts. It installs environments into `.pixi/envs/<name>`.
- radium reads and edits the manifest with its own lossless TOML reader and writer (ADR 0017), so
  the comments and the layout of the user stay.
- R comes only from pixi environments. When a project has no workspace, radium offers to make one
  with `r-base`.
- R packages come from conda-forge as `r-*` packages first. For a package that conda-forge does
  not have, `install.packages()` puts it in the library of the environment. radium shows each such
  unlocked package.
- radium refuses an environment that has no packages for the platform of the computer.

## Consequences

- The pixi CLI and radium can work on the same project.
- radium must follow changes to the pixi manifest and lock file formats.
- A project without pixi needs a workspace before it can run R.

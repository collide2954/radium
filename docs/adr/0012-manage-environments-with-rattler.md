# 0012 Manage environments with rattler in one crate

## Context

The owner wants native pixi support with the conda logic inside radium, not through the pixi
binary. rattler is the conda library of the pixi project.

| Fact | Value | Source |
| --- | --- | --- |
| License of the rattler crates | BSD-3-Clause | crates.io API, 2026-12-03 |
| Newest versions | rattler 0.55.10, rattler_solve 13.0.2, rattler_repodata_gateway 0.38.6, rattler_lock 0.34.16 | crates.io API, 2026-12-03 |
| Solver | resolvo, a CDCL SAT solver that pixi also uses | docs.rs/crate/resolvo |
| Size of the tree | about 476 crates for all platforms, with tokio, reqwest and rustls | `cargo metadata`, 2026-12-03 |
| C code | aws-lc-sys (needs CMake), ring and zstd-sys | `cargo metadata`, 2026-12-03 |

## Decision

- Only the `radium-env` crate uses rattler. Other crates see a trait with no rattler types.
- `radium-env` runs on its own thread with a current-thread tokio runtime. The UI talks to it
  through channels. tokio does not go into the UI.
- `radium-env` finds the workspace, reads the manifest, solves, writes the lock file, installs
  environments and gives the activation for the kernel.
- The license exceptions of rattler are in ADR 0006.

## Consequences

- radium can solve and install without the pixi binary.
- The build is much larger and needs CMake on Windows for aws-lc-sys. The brief has a review item
  to replace aws-lc-rs with ring.
- Network tests run only with `cargo xtask network-tests`.
- `radium-env` is a hole in the proofs, except its own pure code.

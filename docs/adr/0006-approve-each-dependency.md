# 0006 Approve each dependency

## Context

The owner wants very few dependencies. A dependency is acceptable only when it is necessary or
highly rational, for example the GUI toolkit or the conda solver. The owner chose rattler for
environments (ADR 0012). Its tree has crates with licenses that are not on the normal list.

| Crate | License | Used by |
| --- | --- | --- |
| `clipboard-win`, `error-code` | BSL-1.0 | the Windows clipboard of Iced |
| `xxhash-rust` | BSL-1.0 | rattler |
| `libbz2-rs-sys` | bzip2-1.0.6 | the bzip2 packages of rattler |
| `webpki-root-certs` | CDLA-Permissive-2.0 | the TLS root certificates of rattler |

Source: `cargo metadata` of rattler 0.55.10, rattler_solve 13.0.2 and
rattler_repodata_gateway 0.38.6, 2026-12-03.

## Decision

- `design/dependencies.toml` lists each direct dependency with a `requirement`, a `used_by` list,
  a `reason` and an `adr`.
- The pre-commit hook reads `cargo metadata`. It stops a commit when a crate uses a dependency
  that is not on the list, or when an entry does not agree with the manifests.
- Before a new dependency, ask the owner.
- Allowed licenses: MIT, MIT-0, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause,
  BSD-3-Clause, ISC, Zlib, Unicode-3.0, CC0-1.0 and MPL-2.0 without changes.
- `deny.toml` allows the exceptions in the table above for these crates only.
- `cargo deny check` on push checks the licenses, the advisories, the sources and the wildcards.
  Only crates.io is a source. `cargo machete` finds unused dependencies.

## Consequences

- Tools, parsers, formats and test helpers are our own code where this is possible.
- A dependency upgrade changes its entry in the same commit.
- A new crate with an exception license needs a new ADR.

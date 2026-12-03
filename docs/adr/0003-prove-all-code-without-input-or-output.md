# 0003 Prove all code without input or output

## Context

The owner wants proofs as far as the tool permits, as in post (D-177). A test examines some
inputs. A proof examines all inputs. Verus proves the Rust code itself, so a proof cannot
disagree with the program. Verus models integers exactly and floating-point values only at the
bit level.

## Decision

- Verus proves each part that has no input and no output. This includes the rope, the history,
  the protocol codec, the TOML reader and writer, the R lexer and parser, the analysis, the
  formatter, the lint rules and the readers of pixi files.
- New code without input or output gets a specification and a proof in the same step.
- Where Verus cannot work, the code has a hole. `docs/verification.md` tells what each proof
  shows and names each hole.
- These parts stay holes: the Iced views, the window system, rattler and its network code, files,
  processes, the R frontend API and R itself.
- A verified crate opts in with `verify = true` in `[package.metadata.verus]` and uses `vstd`.
- `cargo xtask verus` runs `cargo verus verify --workspace`. The pre-push hook and CI run it.
- Verified concurrent code uses `SeqCst` atomics, because the atomics of `vstd` use only `SeqCst`.
- verusfmt formats the code in `verus!` blocks.

## Consequences

- A push fails if a proof fails.
- The verified crates must compile with the normal compiler and with Verus.
- The documents never say that radium as a whole is verified.
- Proof work makes each step of the pure crates slower.

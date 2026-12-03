# 0001 Record the decisions

## Context

The owner makes many decisions in question rounds. Each session must know these decisions. A
session must not ask again about a decision that has an answer.

## Decision

- `design/brief.toml` records each decision of the owner.
- An ADR in `docs/adr` records each technical decision with its reason. Each ADR has the sections
  Context, Decision and Consequences. The file name is the next number and a short name.
- `docs/adr/README.md` lists each ADR.
- A default that the owner did not confirm goes into `[pending_review]` in the brief.
- Questions to the owner use the question prompt tool. The recommended option is first.

## Consequences

- A new session reads the brief, the glossary, the ADRs and `docs/verification.md` before work.
- A change to a decision changes the brief or adds a new ADR in the same session.

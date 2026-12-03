# 0020 Write our own R tools

## Context

Other R editors use outside tools: air or styler for formatting, lintr for lints, the HTML help
server of R for help, and browser() for debugging. The owner wants these tools to be our own.

## Decision

- `radium-format` formats R code from the lossless syntax tree.
- The lint rules are part of `radium-query`.
- The debugger uses the kernel and the debugging hooks of R: breakpoints, steps and the frames of
  the call stack.
- `radium-rd` reads Rd help files, and radium shows the help in its own view.
- The data viewer shows data frames from the kernel in a fast table view.

## Consequences

- The formatter and the lint rules have proofs (ADR 0003).
- Each tool is a large piece of work. The milestones of the brief give the order.

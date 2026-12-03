# 0009 Run R in an own kernel process

## Context

An IDE can talk to R in three ways: parse the text output of an R process, use a Jupyter kernel,
or load R as a library and use its frontend API. The owner wants the language interface to be our
own.

| Option | Facts | Source |
| --- | --- | --- |
| Text process | oxmacs starts R with `--interactive --no-readline` and reads text. Output, prompts and errors mix. | oxmacs `plugins/r/session.ox` |
| Jupyter | ark and IRkernel exist. Least own code. | posit-dev/ark |
| Frontend API | ark binds to the C API of R that frontends such as RStudio use. Its LSP and DAP are Rust, because they need the live session. MIT license. | github.com/posit-dev/ark, opensource.posit.co/software/ark |

## Decision

- The `radium-kernel` binary is a child process of the IDE.
- It loads `libR` from the active pixi environment at run time: `R.dll`, `libR.dylib` or
  `libR.so`. One radium binary works with each R version.
- It starts R through the frontend API and replaces the console callbacks, so that output,
  prompts, errors and busy states arrive as separate events.
- Only `radium-r-sys` uses `unsafe`. Each unsafe call is in a small safe function. Its name tells
  the condition that makes the call correct.
- The IDE and the kernel talk through our own binary protocol (ADR 0017).
- The protocol does not assume one computer. A later milestone runs the kernel in WSL or over SSH.
- An R crash stops only the kernel. The IDE shows the crash and can start a new kernel.

## Consequences

- radium gets structured output, interrupts, live facts, a graphics device and debugger hooks.
- The frontend API is different on Windows. `radium-r-sys` has a separate start path there.
- R core changes the API that it exports to frontends. The `-sys` crate must follow these
  changes.
- The kernel is a hole in the proofs. The protocol codec has a proof.

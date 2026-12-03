# 0030 Choose the major mode by the file name

## Context

ADR 0029 lets the user visit any file. R files, `pixi.toml`, R Markdown and Quarto files need
different highlighting. Emacs chooses the major mode from the file name with
`auto-mode-alist`. ESS adds the names for R.

| Fact | Value | Source |
| --- | --- | --- |
| ESS names | `.R`, `.r`, `.Rprofile`, `NAMESPACE` and `CITATION` open in `ess-r-mode` | <https://github.com/emacs-ess/ESS/blob/master/lisp/ess-r-mode.el> |
| Emacs TOML | `.toml` opens in `conf-toml-mode` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| R Markdown | `.Rmd` files are Markdown with code chunks | <https://rmarkdown.rstudio.com/lesson-2.html> |
| Quarto | `.qmd` files are Markdown with code cells | <https://quarto.org/docs/computations/r.html> |
| Verus and `str` | `vstd` gives the result of a `str` range slice only through `SliceIndex::index`; the `Index` operator of `str` has a precondition but no postcondition | `vstd` 0.0.0-2026-11-22, `string.rs` |

## Decision

- The crate `radium-mode` has the type `Mode` with `R`, `Toml`, `Markdown` and `Text`.
- `mode_of` uses the text after the last dot, without case: `r` and `rprofile` give R, `toml`
  gives TOML, and `md`, `rmd`, `qmd` and `markdown` give Markdown. The whole names
  `NAMESPACE` and `CITATION` give R. All other names give Text. The `*scratch*` buffer is R.
- `highlight` gives the runs of faces for a mode. Markdown uses the blocks of ADR 0026: fence
  lines get the comment face, R code and R cells get the R faces, and all other blocks get the
  default face.
- Verus proves that the runs of each mode cover the text exactly. One small function, `piece`,
  slices the text. Verus trusts its contract because `vstd` has no postcondition for the `str`
  slice operator.

## Consequences

- The mode line shows the name of the mode.
- Markdown headings, emphasis and links have no faces yet.
- A mode for other languages needs a new variant and a new highlighter.
- The user cannot change the list of names yet. A setting in TOML can come later.

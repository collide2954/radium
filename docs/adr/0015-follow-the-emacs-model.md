# 0015 Follow the Emacs model

## Context

The owner uses Emacs with ESS, vertico, orderless, marginalia, consult, corfu, magit and polymode.
radium must feel like that setup, with R at the center.

## Decision

- radium has the Emacs model: buffers, windows, frames, the minibuffer, `M-x`, the kill ring, the
  mark and the region, keyboard macros and the Emacs keys by default.
- Each action is a named command. Each key binding runs a command. The user can change each
  binding.
- The minibuffer shows candidates in a vertical list. It matches with space-separated parts in
  any order, shows annotations and shows a preview, as vertico, orderless, marginalia and
  consult do.
- In a buffer, a completion popup shows candidates at the point, as corfu does.
- The `r-layout` command puts the script, the console, the plots and the environment in windows.
- Undo works as in Emacs: an undo is also an edit, and the user can undo an undo. The history is a
  tree. The history view moves to any earlier state.

## Consequences

- Users of Emacs and ESS can use their habits.
- The command list serves the keys, `M-x`, the menus and the tests.
- A modal keymap is possible later as a second keymap.

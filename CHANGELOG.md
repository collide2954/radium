# Changelog

All notable changes to radium are in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- The work rules, the design brief, the glossary and the decision records 0001 to 0068.
- The `xtask` gates: the commit message check, the comment and size check, the dependency
  allowlist, the coverage gate and the Verus run.
- The git hooks in `.githooks` and the Claude Code hooks.
- `cargo xtask tools`: it installs the pinned gate tools and Verus in `.tools`.
- `cargo xtask bump patch`: it sets the next patch version and moves the changes in the
  changelog to that version.
- CI on Windows, macOS and Linux.
- `radium-text`: a Verus-proved rope of UTF-8 chunks with edits, slices, char boundaries,
  lines and columns.
- `radium-text`: a Verus-proved document with a tree of states for undo and redo.
- `radium-syntax`: an R lexer and a lossless, error-tolerant R parser. Verus proves that the
  tree keeps each byte of the text in order and that the parser stops on each input.
- `radium-syntax`: highlighting faces for R tokens, with names of called functions and
  parameters.
- `radium-text`: navigation by bytes, char boundaries and line ends, and a proof that offsets
  move to char boundaries after an edit.
- `radium-buffer`: the Emacs buffer model with point, mark, goal column, motion, insert,
  delete, kill and undo. Verus proves that the point and the mark stay on char boundaries.
- `radium-buffer`: the kill ring with yank and yank pop.
- `radium-keymap`: keys, the Emacs key notation, a prefix-free keymap and the default Emacs
  keys.
- `radium-command`: the dispatcher that runs buffer commands from key sequences, with
  self-insert and joined consecutive kills.
- `radium-toml`: a TOML 1.1.0 lexer and a lossless, error-tolerant TOML parser. Verus proves
  that the tree keeps each byte of the text in order and that the parser stops on each input.
- `radium-toml`: highlighting faces for TOML, with table headings, keys, strings, numbers and
  the constants `true` and `false`.
- `radium-face`: the faces and runs that all highlighters share.
- `radium-completion`: the matcher for the minibuffer. It matches space-separated components in
  any order with smart case, as orderless does. Verus proves that the filter is exact.
- `radium-markdown`: the split of Markdown, R Markdown and Quarto text into prose, fences, code
  and code cells. Verus proves that the blocks cover the text.
- `radium-ui` and the `radium` program: the first frame with Iced. It shows the `*scratch*`
  buffer with R highlighting, the point, the mode line and the echo area, and it runs the Emacs
  keys through the dispatcher.
- `radium-minibuffer` and `M-x`: a vertical list of commands that narrows while the user types,
  as in vertico and orderless. Verus proves that the selection is always valid.
- `radium-command`: the list of command names and a run of a command by its name.
- `radium-files`: the file system trait, with files on disk and files in memory for tests.
- `find-file`, `save-buffer` and `switch-to-buffer` with the minibuffer. The mode line shows
  `**` for a changed buffer.
- `radium-mode`: the major mode from the file name, and highlighting for R, TOML, Markdown with
  R cells, and plain text. Verus proves that the faces cover the text.
- `radium-window` and the scroll commands `C-v`, `M-v` and `C-l`. The window follows the point.
  Verus proves that the line of the point stays in the window.
- The custom title bar with drag, double click to maximize, the window controls and resize
  edges. macOS keeps the native traffic lights.
- `M-x` lists and runs the file and window commands.
- `kill-buffer` (`C-x k`), `write-file` (`C-x C-w`) and mouse wheel scrolling.
- `revert-buffer` and `revert-buffer-quick` (`C-x x g`) load the file again.
- `insert-file` (`C-x i`) inserts a file at the point.
- `read-only-mode` (`C-x C-q`) makes a buffer read-only or writable.
- `mark-word` (`M-@`) marks the next word and extends the region by one word.
- `mark-paragraph` (`M-h`) marks the paragraph around the point.
- `upcase-region` (`C-x C-u`), `downcase-region` (`C-x C-l`) and `capitalize-region` change the
  case of the region.
- `delete-duplicate-lines` deletes the later copies of the lines in the region.
- `what-line` shows the line number of the point.
- `untabify` turns the tabs in the region into spaces.
- `radium-search` and incremental search with `C-s` and `C-r`. Verus proves that each shown
  match is a true match and that the search functions skip no match.
- A mouse click moves the point. The active region has a shade.
- `goto-line` (`M-g g`) and `goto-char` (`M-g c`). The other matches of a search in the window have a shade.
- `radium-indent` and R indentation: `TAB`, and electric indentation after `RET` and `}`.
- `indent-region` (`C-M-\`) indents the R lines of the region.
- `quoted-insert` (`C-q`) inserts the next key as a character.
- `fill-paragraph` (`M-q`) fills R comments, roxygen fields and prose at column 70.
- `radium-project` and `project-find-file` (`C-x p f`).
- The directory buffer (`C-x d`) with `RET`, `^`, `g`, `n`, `p` and `q`. Read-only buffers.
- `kill-ring-save` (`M-w`) and `mark-whole-buffer` (`C-x h`).
- Word commands: `M-f`, `M-b`, `M-d` and `M-DEL`.
- `upcase-word` (`M-u`), `downcase-word` (`M-l`) and `capitalize-word` (`M-c`).
- `transpose-chars` (`C-t`), `transpose-words` (`M-t`) and `transpose-lines` (`C-x C-t`).
- `zap-to-char` (`M-z`).
- `kill-whole-line` (`C-S-DEL`, that is Ctrl+Shift+Backspace).
- `describe-key-briefly` (`C-h c` and `C-h k`) names the command of a key.
- `count-words-region` (`M-=`), `count-words` and `what-cursor-position` (`C-x =`).
- `beginning-of-defun` (`C-M-a`) and `end-of-defun` (`C-M-e`) move over top-level R
  expressions, and `mark-defun` (`C-M-h`) marks one with its comments. Verus proves that the scan of `radium-syntax` stops.
- `forward-paragraph` (`M-}`) and `backward-paragraph` (`M-{`) move over blocks between blank
  lines.
- `back-to-indentation` (`M-m`), `delete-horizontal-space` (`M-\`), `just-one-space`
  (`M-SPC`), `open-line` (`C-o`) and `delete-indentation` (`M-^`).
- `delete-blank-lines` (`C-x C-o`) and `delete-trailing-whitespace`.
- `sort-lines` and `reverse-region` reorder the lines of the region.
- A drag with the mouse sets the region.
- Typed text and repeated deletions undo in groups of 20 changes at most. Verus proves the
  join of undo steps.
- R indentation in R cells of Markdown and Quarto buffers.
- `comment-line` (`C-x C-;`) comments and uncomments lines.
- `comment-dwim` (`M-;`) comments the region, starts a comment on a blank line or aligns the
  comment of a line at column 32.
- `insert-assign` (`M--`) inserts ` <- ` and `insert-pipe` (`C-M`, that is Ctrl+Shift+M) inserts
  ` |> ` in R code.
- `query-replace` (`M-%`). The replacement copies the case of the match.
- `forward-sexp` (`C-M-f`) and `backward-sexp` (`C-M-b`) move over balanced R expressions.
  `mark-sexp` (`C-M-SPC`) marks them and `kill-sexp` (`C-M-k`) kills them. `backward-up-list`
  (`C-M-u`) and `down-list` (`C-M-d`) move up and down the groups.
  Verus proves that the scan stops and stays in the text.
- The bundled fonts JetBrains Mono 2.304 and Inter 4.1 (SIL Open Font License 1.1), recorded in
  `design/assets.toml`.

### Fixed

- On macOS, Option with a letter or a digit gives the Meta key, not the character that Option
  types, for example `M-f` and not `M-ƒ`.

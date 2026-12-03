# 0028 Show the minibuffer as a vertical list

## Context

ADR 0015 asks for a minibuffer in the style of vertico. ADR 0025 gives the matcher. The first
prompt is `M-x`, which runs a command by its name.

| Fact | Value | Source |
| --- | --- | --- |
| vertico list | a vertical list of candidates under the prompt; `vertico-count` is 10 | <https://github.com/minad/vertico> |
| vertico count | `vertico-count-format` shows the index of the selection and the number of candidates before the prompt | <https://github.com/minad/vertico> |
| vertico keys | `C-n` and `C-p` (and the arrows) move the selection; `RET` accepts; `vertico-cycle` is off by default | <https://github.com/minad/vertico> |
| Emacs `M-x` | `execute-extended-command` reads a command name with completion and runs it | <https://www.gnu.org/software/emacs/manual/html_node/emacs/M_002dx.html> |

## Decision

- The crate `radium-minibuffer` holds the prompt, the input, the candidates, the indexes of the
  matching candidates and the selection. Verus proves that the selection and each match index
  are always valid.
- The view shows at most 10 candidates above the echo area, with the selection in the accent
  color. The echo area shows the count, the prompt and the input.
- Typing narrows the list. `DEL` deletes the last character of the input. `C-n`, `C-p` and the
  arrows move the selection. The selection does not cycle. `RET` runs the selected command.
  `RET` without a match does nothing. `C-g` and `ESC` close the minibuffer.
- The keys of the minibuffer are fixed in this version.

## Consequences

- The minibuffer can only add or delete at the end of the input. Motion inside the input comes
  later.
- Other prompts, for example `find-file`, use the same minibuffer with other candidates.
- A minibuffer keymap can replace the fixed keys when the keymaps come from TOML.

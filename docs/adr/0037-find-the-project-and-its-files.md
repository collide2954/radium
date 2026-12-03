# 0037 Find the project and its files

## Context

Milestone 1 asks for project files. The glossary defines a project as a folder with a
workspace manifest or a `.git` folder. Emacs has `project-find-file` on `C-x p f`.

| Fact | Value | Source |
| --- | --- | --- |
| Key | `C-x p f` runs `project-find-file` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/progmodes/project.el> |
| Prompt | `Find file in DIRECTORY: `, with names relative to the project root | <https://github.com/emacs-mirror/emacs/blob/master/lisp/progmodes/project.el> (`project--read-file-cpd-relative`) |
| Ignored folders | the version control folders in `vc-directory-exclusion-list`; the VC backend also reads ignore files | <https://github.com/emacs-mirror/emacs/blob/master/lisp/progmodes/project.el> |
| pixi workspace | a pixi workspace has a `pixi.toml` manifest at its root | <https://pixi.sh/latest/reference/pixi_manifest/> |

## Decision

- A new crate `radium-project` finds the root: the nearest folder at or above the start folder
  that has `pixi.toml` or `.git`.
- The crate lists the files below the root through the file system trait (ADR 0029). It skips
  folders whose name starts with a dot, for example `.git` and `.pixi`. It stops at 20000
  files. The names are relative to the root, with `/` between folders, in byte order.
- `C-x p f` asks with `Find file in ROOT: ` and the minibuffer of ADR 0028. Without a project,
  the root is the folder of the current buffer.
- The crate does input and output through the trait, so Verus does not check it. The tests
  use files in memory.

## Consequences

- `.gitignore` files are not read yet. Large folders without a dot, for example `renv`, are in
  the list.
- Emacs asks for a project when there is none. radium uses the current folder.

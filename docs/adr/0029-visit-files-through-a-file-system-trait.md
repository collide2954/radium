# 0029 Visit files through a file system trait

## Context

The frame has one buffer. The user must open, change and save R files. Tests must not use the
disk (work rules: deterministic checks). Emacs gives the names of the commands, the messages and
the mode line flags.

| Fact | Value | Source |
| --- | --- | --- |
| `find-file` | `C-x C-f` visits a file; a file that does not exist gives an empty buffer and the message `(New file)` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| `save-buffer` | `C-x C-s` writes the buffer and shows `Wrote FILE`; an unchanged buffer gives `(No changes need to be saved)`; a buffer without a file asks `File to save in: ` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el>, <https://github.com/emacs-mirror/emacs/blob/master/src/fileio.c> |
| Mode line flag | `%1+` shows `**` for a changed buffer and `--` for an unchanged buffer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/bindings.el> |
| Twin buffer names | the default `post-forward-angle-brackets` style adds the folder names, for example `name<mumble>`; without uniquify, Emacs adds `<2>` | <https://www.gnu.org/software/emacs/manual/html_node/emacs/Uniquify.html> |
| vertico and files | vertico shows the entries of the folder as candidates; folders end with `/` | <https://github.com/minad/vertico> |
| Rust paths | `Path::join`, `Path::parent` and `Path::display` work on Windows, macOS and Linux | <https://doc.rust-lang.org/std/path/struct.Path.html> |

## Decision

- The crate `radium-files` has the trait `FileSystem` with `read`, `write` and `list`, and the
  error `FileError`. `DiskFiles` uses `std::fs`. `MemoryFiles` keeps the files in a map for
  tests.
- `radium-ui` keeps one current visit and a list of other visits. A visit has a buffer, an
  optional path and the text of the last save.
- `C-x C-f` opens the minibuffer with the entries of the folder of the current file, or of the
  start folder. `../` goes to the parent folder. A name with `/` opens that folder. `RET`
  visits the selected entry, or the input when there is no match. `M-RET` visits the input.
- A path that is already visited becomes the current buffer. A twin name gets `<2>`, `<3>` and
  so on.
- `C-x C-s` writes the buffer and shows the Emacs messages. A buffer without a file shows
  `Buffer NAME has no file`.
- `C-x b` lists the other buffers, the most recent first, and then the current buffer.
- The mode line starts with `**` or `--`.

## Consequences

- Tests run the whole find, edit and save flow without the disk.
- Twin names differ from the Emacs default. The folder names can come later.
- `C-x C-s` in a buffer without a file does not ask for a file name yet. `C-x C-w` comes later.
- The check for changes compares the whole text at each frame. A change counter in the
  document can replace it when files are large.
- `radium-files` has no proofs. It is input and output.

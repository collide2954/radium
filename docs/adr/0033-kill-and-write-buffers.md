# 0033 Kill and write buffers

## Context

ADR 0029 visits, saves and switches buffers. The user must also close a buffer and save a
buffer under a new name. The mouse wheel must scroll the window (ADR 0031).

| Fact | Value | Source |
| --- | --- | --- |
| `kill-buffer` | `C-x k` reads a buffer name with the prompt `Kill buffer: `; it asks before it kills a modified buffer that visits a file | <https://github.com/emacs-mirror/emacs/blob/master/src/buffer.c> |
| `write-file` | `C-x C-w` reads a file name with the prompt `Write file: ` and then visits the new file name | <https://github.com/emacs-mirror/emacs/blob/master/lisp/files.el> |
| Mouse wheel | `mouse-wheel-scroll-amount` is 1 line for each wheel event, with `mouse-wheel-progressive-speed` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/mwheel.el> |
| Iced wheel | the `on_scroll` handler of `mouse_area` gives a `ScrollDelta` in lines or in pixels | <https://docs.rs/iced/0.14.0/iced/widget/fn.mouse_area.html> |

## Decision

- `C-x k` lists the current buffer first and then the other buffers. `RET` kills the selected
  buffer. A changed buffer that visits a file asks `Buffer NAME modified; kill anyway? ` with
  the answers `yes` and `no`. When the current buffer goes, the most recent other buffer
  becomes current. When no buffer is left, a new `*scratch*` buffer appears.
- `C-x C-w` uses the file prompt of `C-x C-f`. It writes the buffer, then the buffer visits the
  new file, takes the file name and the major mode of the file. The buffer keeps its name when
  the file name is the same.
- The mouse wheel scrolls 3 lines for each step, or the pixel distance divided by the line
  height. The point moves into the window. The text does not scroll beyond the last full
  window.
- `M-x` lists these commands too.

## Consequences

- The kill question has only `yes` and `no`. Emacs 29 can also save the buffer from the
  question.
- The wheel moves 3 lines and not 1 line as in Emacs, because 3 lines is the usual system
  setting on Windows. A setting can change it later.

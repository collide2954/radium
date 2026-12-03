# 0031 Keep the point in the window

## Context

A buffer can have more lines than the window can show. The point must stay on the screen.
Emacs gives the scroll commands and their defaults.

| Fact | Value | Source |
| --- | --- | --- |
| Recenter | when the point leaves the window and `scroll-conservatively` is 0 (the default), Emacs puts the line of the point in the middle | <https://github.com/emacs-mirror/emacs/blob/master/src/xdisp.c> |
| Screen scroll | `C-v` and `M-v` scroll by the window height less `next-screen-context-lines`, which is 2 | <https://github.com/emacs-mirror/emacs/blob/master/src/window.c> |
| Scroll limits | the scroll signals `beginning-of-buffer` or `end-of-buffer` at the limits; the point moves into the window when the scroll puts it outside | <https://github.com/emacs-mirror/emacs/blob/master/src/window.c> |
| `C-l` | `recenter-top-bottom` cycles through `recenter-positions`, which is `(middle top bottom)` | <https://github.com/emacs-mirror/emacs/blob/master/lisp/window.el> |
| Iced window events | `window::Event::Opened` and `window::Event::Resized` give the size of the window | <https://docs.rs/iced/0.14.0/iced/window/enum.Event.html> |

## Decision

- The crate `radium-window` has the type `Window` with the top line and the number of rows.
  Verus proves that `follow` and the three placing functions put the line inside the window,
  and that `nearest` gives a line inside the window.
- Each visit has its own window. After each key and each resize, the window follows the point.
- `radium-ui` computes the rows from the height of the frame, the font size, the line height
  1.3 of Iced, the mode line, the echo area and the shown candidates. Before the first size
  event, the window has 40 rows.
- `C-v` and `<next>` scroll forward and `M-v` and `<prior>` scroll back by the rows less 2.
  When the end or the start is already in the window, the echo area shows `End of buffer` or
  `Beginning of buffer`. The point moves into the window with `next-line` and
  `previous-line`, so it keeps its goal column.
- `C-l` puts the line of the point in the middle, at the top and at the bottom, in turn.
- The view shows only the lines of the window.

## Consequences

- The mouse wheel does not scroll the text yet.
- A long line that wraps takes more than one row, so the last rows can be hidden. Truncated
  lines can come with horizontal scroll.
- The highlighting still covers the whole text at each frame. A cache can come later.

# 0035 Place the point with the mouse and show the region

## Context

An IDE must move the point with a mouse click. Emacs also shows the region when the mark is
active (`transient-mark-mode`, on by default). radium kept the mark, but the user did not see
the region.

| Fact | Value | Source |
| --- | --- | --- |
| Click | `mouse-1` runs `mouse-set-point`; the point goes to the character under the pointer | <https://github.com/emacs-mirror/emacs/blob/master/lisp/mouse.el> |
| Active mark | `set-mark-command` and `exchange-point-and-mark` activate the mark; a change of the text and `keyboard-quit` deactivate it | <https://github.com/emacs-mirror/emacs/blob/master/lisp/simple.el> |
| Search and region | at the end of a search, Emacs pushes the mark only when the mark is not active | <https://github.com/emacs-mirror/emacs/blob/master/lisp/isearch.el> (`isearch-done`) |
| Pointer position | `mouse_area::on_move` gives the position relative to the area | <https://docs.rs/iced/0.14.0/iced/widget/fn.mouse_area.html> |
| Glyph width | JetBrains Mono has an advance width of 600 units for 1000 units per em (the `head` and `hhea` tables of the bundled font) | <https://github.com/JetBrains/JetBrainsMono> |
| Line height | the Iced text line height is 1.3 times the font size by default | <https://docs.rs/iced/0.14.0/iced/widget/text/enum.LineHeight.html> |

## Decision

- The editor area keeps the last pointer position. A click goes to the cell under the pointer:
  the row is the distance from the top divided by 1.3 times the code size; the column is the
  distance from the left divided by 0.6 times the code size. A column after the line end goes
  to the line end. A row after the last line goes to the last line.
- A click ends an incremental search. A click does nothing while the minibuffer is open.
- `radium-buffer` keeps an active flag with the mark. `C-SPC` and `C-x C-x` set it. Each change
  of the text and `C-g` clear it. The view shades the region while the flag is set.
- The match of a search has a stronger shade than the region.

## Consequences

- The cell math assumes one fixed advance for each character. Characters from a fallback font,
  wide characters and tabs can have another width, so a click on such a line can go to a
  near column. A measured layout can replace the math later.
- Drag to select, double click on a word and `mouse-2` are not there yet.

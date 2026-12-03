# 0032 Draw a custom title bar

## Context

The owner chose a custom title bar (brief: `title_bar`). The title bar must work on Windows,
macOS and Linux. The window must still move, resize, minimize, maximize and close.

| Fact | Value | Source |
| --- | --- | --- |
| Iced window settings | `decorations` turns the system title bar and border off; `platform_specific` has `title_hidden`, `titlebar_transparent` and `fullsize_content_view` on macOS and `undecorated_shadow` on Windows | <https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html> |
| Iced window tasks | `drag`, `drag_resize`, `toggle_maximize`, `minimize` and `close` act on a window by its id; `latest` gives the id | <https://docs.rs/iced/0.14.0/iced/window/index.html> |
| winit drag resize | `drag_resize_window` works on Windows, X11 and Wayland; on macOS it always gives `NotSupported` | winit 0.30.13, `src/window.rs` |
| Windows guidance | a custom title bar keeps the caption buttons as high as the title bar and keeps a drag region | <https://learn.microsoft.com/en-us/windows/apps/develop/title-bar> |

## Decision

- On Windows and Linux, radium turns the system decorations off. The title bar has the title
  of the frame and three controls: minimize, maximize and close. The controls are icons that
  radium draws on a canvas. The close control turns red on hover.
- A press on the title starts a window drag. A double click toggles the maximized state.
- Strips of 4 pixels at the edges and the corners start a resize in their direction.
- On Windows, the undecorated window keeps its shadow.
- On macOS, radium keeps the native traffic lights. The system title bar is transparent and
  the content fills the full window, so the radium title bar shows under the traffic lights.
  It leaves 72 pixels free on the left.
- The title bar is 32 pixels high. Each control is 46 pixels wide.

## Consequences

- The Windows 11 snap layouts menu on the maximize control is not available.
- On Wayland, the compositor can draw its own decorations if it does not accept client-side
  decorations.
- A menu bar and a buffer tab line can go into the title bar later.
- The test suite does not click the controls. The tests check the tasks, the styles and the
  layout. A manual check closed the window from the close control on X11.

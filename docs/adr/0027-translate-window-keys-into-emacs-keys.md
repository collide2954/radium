# 0027 Translate window system keys into Emacs keys

## Context

The first frame must give the keys of the window system to the dispatcher of ADR 0015. Iced
gives key events from winit. Emacs reads Alt as Meta, and a shifted letter as the capital
letter.

| Fact | Value | Source |
| --- | --- | --- |
| Iced key event | `KeyPressed` has `key`, `modified_key` (all modifiers except Ctrl), `modifiers` and `text` | `iced_core` 0.14.0, `src/keyboard/event.rs`; <https://docs.rs/iced/0.14.0/iced/keyboard/enum.Event.html> |
| Iced key listener | `keyboard::listen` gives the key events that no widget used | `iced_futures` 0.14.0, `src/keyboard.rs` |
| Emacs Meta | on most keyboards the Alt key is Meta | <https://www.gnu.org/software/emacs/manual/html_node/emacs/Modifier-Keys.html> |
| Emacs shift | a shifted letter is the capital letter, not `S-` and the letter | <https://www.gnu.org/software/emacs/manual/html_node/emacs/Modifier-Keys.html> |
| macOS Option | winit puts the effect of Option into the logical key, so Option+f gives `ƒ` and Option+e gives a dead key; `option_as_alt` turns this off | `winit` 0.30.13, `src/platform_impl/macos/event.rs` and `src/platform/macos.rs` |
| Iced macOS settings | `PlatformSpecific` for macOS has only `title_hidden`, `titlebar_transparent` and `fullsize_content_view`, so Iced cannot set `option_as_alt` | `iced_core` 0.14.0, `src/window/settings/macos.rs`; `iced_winit` 0.14.1, `src/conversion.rs` |

## Decision

- The crate `radium-ui` holds the state of the application, the view, the design tokens, the
  string table and the key translation. The crate `radium` holds only `main.rs`.
- Ctrl becomes `C-`, Alt becomes `M-` and the logo key becomes `s-`.
- For a character key, the character comes from `modified_key`, so Shift is part of the
  character. Shift becomes `S-` only for named keys, for example `S-<left>`.
- With Meta, when `modified_key` is not one ASCII character, the character comes from `key`,
  the key without modifiers. Shift then gives the capital letter or the shifted character of
  the US layout, for example `5` becomes `%`. Thus Option+f is `M-f` and Option+Shift+5 is
  `M-%` on macOS. On Windows and Linux, Alt does not change `modified_key`, so nothing changes.
- The function keys F1 to F24 become `<f1>` to `<f24>`. Keys with no Emacs name, for example
  a key that is only a modifier, make no key.
- The first frame uses the title bar of the system. The custom title bar of ADR 0018 comes later.
- The frame uses the bundled fonts of ADR 0018: JetBrains Mono 2.304 for code and Inter 4.1 for
  the interface. `design/assets.toml` records their sources, licenses and SHA-256 checksums.
- The view lays out the whole buffer again for each change. A view of only the visible lines
  comes with large files.

## Consequences

- The tests of the key translation and of the application state run without a window.
- On macOS, the Option key is Meta. A setting for the other macOS behavior can come later.
- On macOS with a layout that is not the US layout, Meta with Shift uses the US shifted
  character. When Iced can set `option_as_alt`, radium can use it in place of this rule.
- No test runs on a real macOS keyboard. The tests give the events that winit makes.
- The layout code is in `radium-ui`, and Verus does not prove it (see `docs/verification.md`).

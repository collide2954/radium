# 0018 Build the user interface with Iced

## Context

The owner chose Iced. Iced 0.14.0 is the newest release on crates.io (2026-12-03). The owner
chose a dark graphite theme with one accent color, bundled fonts, a custom title bar and all
interface text in string tables.

## Decision

- radium uses Iced 0.14.0 without default features. It enables only the features that it needs,
  for example `wgpu`, `tiny-skia`, `canvas`, `crisp`, `web-colors`, `thread-pool`, `wayland` and
  `x11`. It does not enable `tokio`.
- The UI asks for frames only while something moves. When nothing moves, it uses no CPU.
- All motion uses a critically damped spring with a closed-form step. A reduced-motion setting
  snaps each spring to its target.
- All colors, spacing values and corner radii are design tokens in one module. The accent is
  radium glow green, #6EE7A8.
- The fonts are JetBrains Mono for code and Inter for the interface. radium bundles them.
- radium draws its own title bar on all three systems, with the window controls and drag areas.
- All interface text comes from string tables. English is the only language for now.
- `iced_test` tests the views without a window.

## Consequences

- The custom title bar needs work on each system: drag, resize, double click, snap layouts on
  Windows and the window buttons on macOS.
- The state and the update logic have unit tests without a window.

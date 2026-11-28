# GPUI Kit sandbox

A disposable lab bench for [GPUI Kit](https://gpui-kit.com) 0.11.0 — the
component layer over Zed's GPUI. It is not wired into TurtleOS or Quickshell.
The point is to answer questions about ergonomics, rendering, input, and
theming before any of it is considered for real surfaces.

The app reads the active Omarchy palette from
`~/.local/state/omarchy/current/theme/colors.toml` and projects it onto GPUI
Kit's theme, so the showcase is tinted by whatever `omarchy theme set` last
applied. It follows live theme switches within about two seconds, and the
header has a manual reload button.

There are two older experiments next door: `../gpui-playground` (vanilla GPUI,
one commit) and `../gpui-scaffold` (vanilla GPUI, multi-view scaffold). This one
is specifically **gpui-kit**, and it is intentionally small.

## Run

```sh
cargo run
SHOWCASE_TAB=2 cargo run   # 0 controls, 1 inputs, 2 feedback, 3 data
cargo test                 # palette parsing and theme mapping
```

The first build compiles GPUI and its dependency graph and takes a while on this
8 GiB Asahi machine. `.cargo/config.toml` caps Cargo at two parallel jobs and the
dev profile drops debuginfo, which keeps memory and disk use down. If the build
stalls or the desktop gets sluggish, lower `jobs` to 1.

On Omarchy the new window is tiled by the compositor, so the requested 980x760
centered bounds are ignored; toggle it floating if you want a predictable
window. The surface sets `app_id = "gpui-kit-sandbox"` and the title
`GPUI Kit × Omarchy`, so Hyprland rules can match it.

Verified 2026-11-27 on this machine: clean `cargo check`, ~7 min first build,
~114 MB idle RSS, Wayland + Asahi Vulkan, keyboard focus order, and input→echo
updates all worked. The palette matched Catppuccin Mocha (dark), Catppuccin
Latte (light), and Claude (dark) across runs, including the alert, tag, progress,
and avatar colours. A live switch from Catppuccin Latte to Claude dark was
observed in a running window, so the 2s generation poll did repaint without a
restart. The header reload button shares the same code path.

Optional backends/features:

```sh
cargo run --features gpui-fast   # alternate retained renderer/layout engine
cargo run --features inspector   # GPUI inspector
cargo check --all-targets
```

## Requirements

- Rust 1.92+ (GPUI Kit's locked `gpui-pre` dependency requires it; this machine
  has 1.100).
- A Wayland or X11 session with a working Vulkan driver.
- Arch packages already present here: `base-devel`, `wayland`, `libxkbcommon`,
  `fontconfig`, `freetype2`, `libxcb`, `vulkan-icd-loader`, `clang`, `cmake`.
  On Debian/Ubuntu the equivalent list is in the
  [installation docs](https://gpui-kit.com/docs/installation).
- Asahi: `/usr/share/vulkan/icd.d/asahi_icd.aarch64.json` provides
  `libvulkan_asahi.so`. If the window fails to open, check that first.

## Showcase

Four tabs, all rendered from live GPUI Kit components:

- **Controls** — button variants and sizes, checkbox, switch, radio group, tags,
  badges, and the add-row state demo.
- **Inputs** — single-line input with a live echo subscription, auto-growing
  textarea, and a disabled input bound to the same state.
- **Feedback** — alert variants, determinate and indeterminate progress,
  spinner, skeleton, avatars, and a badge overlay.
- **Data** — the active Omarchy theme as a description list, accordion, and
  separators.

## What to probe

- **Text/IME:** type a CJK string, emoji, and a combining character in the input;
  confirm pre-edit and commit behave, then paste multi-line text.
- **Focus:** Tab through the tabs, buttons, input, textarea, checkbox, switch,
  and radio group. Check the focus ring and that Space/Enter activate controls.
- **Theming:** run `omarchy theme set cyberpunk` while the app is open; confirm
  the backgrounds, accent, borders, tags, and alerts all change within ~2s. Then
  try a light theme and check that text/foreground contrast still works.
- **State:** add rows, type, toggle controls, switch tabs; check that unrelated
  redraws do not reset `InputState` or lose focus.
- **Cost:** `ps -o rss,comm -C gpui-kit-sandbox`, and compare startup and input
  latency to Quickshell.
- **Accessibility:** run the app under Orca and see what the checkbox, switch,
  and button announce. GPUI uses AccessKit; the component docs claim roles and
  names are wired.

## Known edges

- Omarchy defines roughly twenty colours; GPUI Kit exposes over a hundred
  tokens. The mapping is deliberate but heuristic: borders are foreground at 15%
  alpha, hovers/actives are lightened/darkened accent, and secondary surfaces use
  `lighter_background`. A theme with unusual contrast may need per-token tweaks.
- GPUI Kit `0.11.0` pins GPUI snapshot `gpui-pre = 0.3.14`. Treat the API as
  pre-1.0; do not copy code between Kit releases without checking the migration.
- Linux screen capture is not available in GPUI. Layer-shell support exists in
  the community `gpui-ce` line, not necessarily in this snapshot; do not plan a
  bar replacement around it without testing.
- This app uses client-side window decoration. Wayland compositor rules
  (floating, blur, gaps) apply to it like any other client window.

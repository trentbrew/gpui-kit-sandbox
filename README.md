# GPUI Kit sandbox

A disposable lab bench for [GPUI Kit](https://gpui-kit.com) 0.11.0 — the
component layer over Zed's GPUI. It is not wired into TurtleOS, Omarchy, or
Quickshell. The point is to answer questions about ergonomics, rendering, input,
and theming before any of it is considered for real surfaces.

There are two older experiments next door: `../gpui-playground` (vanilla GPUI,
one commit) and `../gpui-scaffold` (vanilla GPUI, multi-view scaffold). This one
is specifically **gpui-kit**, and it is intentionally small.

## Run

```sh
cargo run
```

The first build compiles GPUI and its dependency graph and takes a while on this
8 GiB Asahi machine. `.cargo/config.toml` caps Cargo at two parallel jobs and the
dev profile drops debuginfo, which keeps memory and disk use down. If the build
stalls or the desktop gets sluggish, lower `jobs` to 1.

On Omarchy the new window is tiled by the compositor, so the requested 900x640
centered bounds are ignored; toggle it floating if you want a predictable
window. The surface sets `app_id = "gpui-kit-sandbox"` and the title
`GPUI Kit sandbox`, so Hyprland rules can match it.

Verified 2026-11-27 on this machine: clean `cargo check`, ~7 min first build,
~114 MB idle RSS, Wayland + Asahi Vulkan, keyboard focus order, light/dark
theme switching, and input→echo updates all worked.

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

## What to probe

- **Text/IME:** type a CJK string, emoji, and a combining character in the input;
  confirm pre-edit and commit behave, then paste multi-line text.
- **Focus:** Tab through the theme button, add-row button, input, checkbox, and
  switch. Check the focus ring and that Space/Enter activate controls.
- **Theming:** toggle light/dark and watch whether the input, focus ring, and
  muted rows all follow the theme tokens.
- **State:** add rows, type, toggle controls; check that unrelated redraws do not
  reset `InputState` or lose focus.
- **Cost:** `ps -o rss,comm -C gpui-kit-sandbox`, and compare startup and input
  latency to Quickshell.
- **Accessibility:** run the app under Orca and see what the checkbox, switch,
  and button announce. GPUI uses AccessKit; the component docs claim roles and
  names are wired.

## Known edges

- GPUI Kit `0.11.0` pins GPUI snapshot `gpui-pre = 0.3.14`. Treat the API as
  pre-1.0; do not copy code between Kit releases without checking the migration.
- Linux screen capture is not available in GPUI. Layer-shell support exists in
  the community `gpui-ce` line, not necessarily in this snapshot; do not plan a
  bar replacement around it without testing.
- This app uses client-side window decoration. Wayland compositor rules
  (floating, blur, gaps) apply to it like any other client window.

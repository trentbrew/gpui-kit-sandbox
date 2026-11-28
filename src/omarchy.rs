//! Read the active Omarchy theme and project it onto GPUI Kit's theme.
//!
//! Omarchy keeps the authoritative palette at
//! `~/.local/state/omarchy/current/theme/colors.toml` (with a legacy fallback
//! under `~/.config/omarchy/current/theme`). GPUI Kit exposes its colours as
//! plain fields on `Theme`, so we switch to the matching light/dark default
//! first, then overwrite the palette.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Hsla, rgb, rgba};

#[derive(Clone, Debug)]
pub struct OmarchyTheme {
    pub name: String,
    pub mode: ThemeMode,
    palette: Palette,
}

#[derive(Clone, Debug)]
struct Palette {
    background: Hsla,
    foreground: Hsla,
    accent: Hsla,
    selection: Hsla,
    muted: Hsla,
    lighter: Hsla,
    darker: Hsla,
    dark: Hsla,
    red: Hsla,
    yellow: Hsla,
    green: Hsla,
    blue: Hsla,
    cyan: Hsla,
    magenta: Hsla,
}

/// Apply the active Omarchy theme. Returns `None` when no Omarchy theme files
/// are present, leaving GPUI's own theme untouched.
pub fn apply(cx: &mut App) -> Option<OmarchyTheme> {
    let theme = current()?;

    // Start from a coherent built-in light/dark theme so every field has a
    // sensible value, then project the Omarchy palette over it.
    Theme::change(theme.mode, None, cx);
    let palette = theme.palette.clone();
    Theme::update(cx, |theme| apply_palette(theme, &palette));

    Some(theme)
}

/// A token that changes whenever Omarchy switches or rewrites a theme.
pub fn generation() -> String {
    let state = state_dir();
    let generation = fs::read_to_string(state.join("theme.generation")).unwrap_or_default();
    let modified = fs::metadata(theme_dir().join("colors.toml"))
        .and_then(|meta| meta.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    format!("{generation}:{modified:?}")
}

pub fn mode_label(mode: ThemeMode) -> &'static str {
    if mode.is_dark() { "dark" } else { "light" }
}

fn current() -> Option<OmarchyTheme> {
    let dir = theme_dir();
    let text = fs::read_to_string(dir.join("colors.toml")).ok()?;
    let name = fs::read_to_string(state_dir().join("theme.name"))
        .ok()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "omarchy".to_string());
    let mode = match parse_mode(&text) {
        Some("light") => ThemeMode::Light,
        _ => ThemeMode::Dark,
    };

    Some(OmarchyTheme {
        name,
        mode,
        palette: parse_palette(&text),
    })
}

fn state_dir() -> PathBuf {
    home().join(".local/state/omarchy/current")
}

fn theme_dir() -> PathBuf {
    let state = state_dir().join("theme");
    if state.join("colors.toml").is_file() {
        state
    } else {
        home().join(".config/omarchy/current/theme")
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into()))
}

fn parse_mode(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "mode").then(|| value.trim().trim_matches('"'))
    })
}

fn parse_palette(text: &str) -> Palette {
    let mut values = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            values.insert(
                key.trim().to_string(),
                value.trim().trim_matches('"').to_string(),
            );
        }
    }

    let get = |key: &str| values.get(key).and_then(|value| hex(value));

    let background = get("background").unwrap_or_else(|| rgb(0x101010).into());
    let foreground = get("foreground").unwrap_or_else(|| rgb(0xf2f2f2).into());
    let accent = get("accent").unwrap_or(foreground);
    let lighter = get("lighter_background").unwrap_or_else(|| lighten(background, 0.06));
    let darker = get("darker_background").unwrap_or_else(|| darken(background, 0.03));
    let dark = get("dark_background").unwrap_or(darker);

    Palette {
        background,
        foreground,
        accent,
        selection: get("selection").unwrap_or_else(|| alpha(accent, 0.25)),
        muted: get("muted").unwrap_or_else(|| alpha(foreground, 0.55)),
        lighter,
        darker,
        dark,
        red: get("red").unwrap_or_else(|| rgb(0xff5b5b).into()),
        yellow: get("yellow").unwrap_or_else(|| rgb(0xffaf0b).into()),
        green: get("green").unwrap_or_else(|| rgb(0x58c66e).into()),
        blue: get("blue").unwrap_or_else(|| rgb(0x2671f4).into()),
        cyan: get("cyan").unwrap_or_else(|| rgb(0x00c3c5).into()),
        magenta: get("magenta").unwrap_or_else(|| rgb(0xd488ec).into()),
    }
}

fn hex(value: &str) -> Option<Hsla> {
    let value = value.trim().trim_start_matches('#');
    let number = u32::from_str_radix(value, 16).ok()?;
    match value.len() {
        6 => Some(rgb(number).into()),
        8 => Some(rgba(number).into()),
        _ => None,
    }
}

fn alpha(color: Hsla, factor: f32) -> Hsla {
    Hsla { a: factor, ..color }
}

fn lighten(color: Hsla, amount: f32) -> Hsla {
    Hsla {
        l: (color.l + amount).min(1.0),
        ..color
    }
}

fn darken(color: Hsla, amount: f32) -> Hsla {
    Hsla {
        l: (color.l - amount).max(0.0),
        ..color
    }
}

/// Pick near-black or near-white text for a filled colour.
fn readable_on(color: Hsla) -> Hsla {
    let rgb = color.to_rgb();
    let luminance = 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b;
    if luminance > 0.55 {
        Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.08,
            a: 1.0,
        }
    } else {
        Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.98,
            a: 1.0,
        }
    }
}

fn apply_palette(theme: &mut Theme, p: &Palette) {
    let accent_fg = readable_on(p.accent);
    let on_red = readable_on(p.red);
    let on_green = readable_on(p.green);
    let on_yellow = readable_on(p.yellow);
    let on_blue = readable_on(p.blue);
    let border = alpha(p.foreground, 0.15);

    // Base surfaces and text.
    theme.background = p.background;
    theme.foreground = p.foreground;
    theme.popover = p.lighter;
    theme.popover_foreground = p.foreground;
    theme.muted = p.lighter;
    theme.muted_foreground = p.muted;
    theme.accent = p.accent;
    theme.accent_foreground = accent_fg;
    theme.selection = p.selection;
    theme.caret = p.accent;
    theme.border = border;
    theme.input = p.darker;
    theme.ring = p.accent;
    theme.overlay = alpha(p.background, 0.55);
    theme.window_border = p.lighter;

    // Primary / secondary.
    theme.primary = p.accent;
    theme.primary_foreground = accent_fg;
    theme.primary_hover = lighten(p.accent, 0.06);
    theme.primary_active = darken(p.accent, 0.08);
    theme.secondary = p.lighter;
    theme.secondary_foreground = p.foreground;
    theme.secondary_hover = lighten(p.lighter, 0.04);
    theme.secondary_active = darken(p.lighter, 0.06);

    // Status colours.
    theme.danger = p.red;
    theme.danger_foreground = on_red;
    theme.danger_hover = lighten(p.red, 0.06);
    theme.danger_active = darken(p.red, 0.08);
    theme.success = p.green;
    theme.success_foreground = on_green;
    theme.success_hover = lighten(p.green, 0.06);
    theme.success_active = darken(p.green, 0.08);
    theme.warning = p.yellow;
    theme.warning_foreground = on_yellow;
    theme.warning_hover = lighten(p.yellow, 0.06);
    theme.warning_active = darken(p.yellow, 0.08);
    theme.info = p.blue;
    theme.info_foreground = on_blue;
    theme.info_hover = lighten(p.blue, 0.06);
    theme.info_active = darken(p.blue, 0.08);

    // Links.
    theme.link = p.blue;
    theme.link_hover = lighten(p.blue, 0.08);
    theme.link_active = darken(p.blue, 0.08);

    // Buttons.
    theme.button = p.lighter;
    theme.button_hover = lighten(p.lighter, 0.04);
    theme.button_active = darken(p.lighter, 0.06);
    theme.button_foreground = p.foreground;
    theme.button_primary = p.accent;
    theme.button_primary_hover = lighten(p.accent, 0.06);
    theme.button_primary_active = darken(p.accent, 0.08);
    theme.button_primary_foreground = accent_fg;
    theme.button_secondary = p.lighter;
    theme.button_secondary_hover = lighten(p.lighter, 0.04);
    theme.button_secondary_active = darken(p.lighter, 0.06);
    theme.button_secondary_foreground = p.foreground;
    theme.button_danger = p.red;
    theme.button_danger_hover = lighten(p.red, 0.06);
    theme.button_danger_active = darken(p.red, 0.08);
    theme.button_danger_foreground = on_red;
    theme.button_success = p.green;
    theme.button_success_hover = lighten(p.green, 0.06);
    theme.button_success_active = darken(p.green, 0.08);
    theme.button_success_foreground = on_green;
    theme.button_warning = p.yellow;
    theme.button_warning_hover = lighten(p.yellow, 0.06);
    theme.button_warning_active = darken(p.yellow, 0.08);
    theme.button_warning_foreground = on_yellow;
    theme.button_info = p.blue;
    theme.button_info_hover = lighten(p.blue, 0.06);
    theme.button_info_active = darken(p.blue, 0.08);
    theme.button_info_foreground = on_blue;

    // Tabs and navigation.
    theme.tab_bar = p.dark;
    theme.tab_bar_segmented = p.lighter;
    theme.tab = p.dark;
    theme.tab_active = p.lighter;
    theme.tab_foreground = p.muted;
    theme.tab_active_foreground = p.foreground;
    theme.sidebar = p.dark;
    theme.sidebar_foreground = p.foreground;
    theme.sidebar_border = border;
    theme.sidebar_accent = p.lighter;
    theme.sidebar_accent_foreground = p.foreground;
    theme.sidebar_primary = p.accent;
    theme.sidebar_primary_foreground = accent_fg;

    // Lists and tables.
    theme.colors.list = p.background;
    theme.colors.list_hover = p.lighter;
    theme.colors.list_active = p.selection;
    theme.colors.list_active_border = p.accent;
    theme.colors.list_even = p.dark;
    theme.colors.list_head = p.dark;
    theme.colors.list_highlight_foreground = accent_fg;
    theme.table = p.background;
    theme.table_hover = p.lighter;
    theme.table_active = p.selection;
    theme.table_active_border = p.accent;
    theme.table_even = p.dark;
    theme.table_head = p.dark;
    theme.table_head_foreground = p.muted;
    theme.table_foot = p.dark;
    theme.table_foot_foreground = p.muted;
    theme.table_row_border = border;

    // Misc chrome.
    theme.scrollbar = p.background;
    theme.scrollbar_thumb = alpha(p.foreground, 0.3);
    theme.scrollbar_thumb_hover = alpha(p.foreground, 0.45);
    theme.title_bar = p.dark;
    theme.title_bar_border = border;
    theme.status_bar = p.dark;
    theme.status_bar_border = border;
    theme.switch = p.accent;
    theme.switch_thumb = accent_fg;
    theme.slider_bar = p.accent;
    theme.slider_thumb = p.foreground;
    theme.skeleton = p.lighter;
    theme.progress_bar = p.accent;
    theme.drop_target = alpha(p.accent, 0.2);
    theme.drag_border = p.accent;
    theme.chart_bullish = p.green;
    theme.chart_bearish = p.red;
    theme.chart_grid = border;
    theme.accordion = p.lighter;
    theme.group_box = p.lighter;
    theme.group_box_foreground = p.foreground;
    theme.description_list_label = p.dark;
    theme.description_list_label_foreground = p.muted;
    theme.red = p.red;
    theme.green = p.green;
    theme.blue = p.blue;
    theme.yellow = p.yellow;
    theme.magenta = p.magenta;
    theme.cyan = p.cyan;
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"
# synthetic Omarchy palette
mode = "dark"

accent = "#ff00c8"
selection = "#1e1e3f"
muted = "#8085a6"
background = "#0c0c1d"
lighter_background = "#1e1e3f"
darker_background = "#05050c"
foreground = "#eceff4"

red = "#ff3d00"
yellow = "#ffe601"
green = "#00ffcc"
blue = "#6aaeff"
"##;

    #[test]
    fn parses_mode_and_palette() {
        let palette = parse_palette(SAMPLE);
        assert_eq!(parse_mode(SAMPLE), Some("dark"));
        assert_eq!(palette.background, rgb(0x0c0c1d).into());
        assert_eq!(palette.foreground, rgb(0xeceff4).into());
        assert_eq!(palette.accent, rgb(0xff00c8).into());
        assert_eq!(palette.lighter, rgb(0x1e1e3f).into());
    }

    #[test]
    fn maps_palette_onto_theme_fields() {
        let palette = parse_palette(SAMPLE);
        let mut theme = Theme::default();
        apply_palette(&mut theme, &palette);

        assert_eq!(theme.background, palette.background);
        assert_eq!(theme.foreground, palette.foreground);
        assert_eq!(theme.primary, palette.accent);
        assert_eq!(theme.primary_foreground, readable_on(palette.accent));
        assert_eq!(theme.button_primary, palette.accent);
        assert_eq!(theme.danger, palette.red);
        assert_eq!(theme.border, alpha(palette.foreground, 0.15));
        assert_eq!(theme.colors.list, palette.background);
        assert_eq!(theme.tab_bar, palette.dark);
    }

    #[test]
    fn hex_accepts_rgb_and_rgba() {
        assert_eq!(hex("#0c0c1d"), Some(rgb(0x0c0c1d).into()));
        assert_eq!(hex("0c0c1d80"), Some(rgba(0x0c0c1d80).into()));
        assert_eq!(hex("nope"), None);
    }
}

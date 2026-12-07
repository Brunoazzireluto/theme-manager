//! Convert an Omarchy `colors.toml` into a Noctalia palette (format v2).
//!
//! Noctalia (v5) loads custom palettes from `~/.config/noctalia/palettes/<name>.json`
//! and switches to one with `noctalia msg color-scheme-set custom <name>`.
//!
//! Two `colors.toml` dialects exist in the wild and both are accepted:
//! * named keys (current Omarchy): `accent`, `background`, `red`, `bright_red`,
//!   `muted`, `lighter_background`, ...
//! * legacy ANSI keys: `color0` … `color15`, `cursor`, `selection_background`, ...
//!
//! Terminal colours follow Omarchy's own `alacritty.toml.tpl` mapping, so the
//! terminal looks identical on Omarchy and under Noctalia.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::theme::colors::parse_hex_color;

pub type Rgb = (u8, u8, u8);

/// Every colour the palette needs, resolved with fallbacks.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedColors {
    pub mode_light: bool,
    pub background: Rgb,
    pub foreground: Rgb,
    pub accent: Rgb,
    pub lighter_background: Rgb,
    pub darker_background: Rgb,
    pub dark_foreground: Rgb,
    pub bright_foreground: Rgb,
    pub muted: Rgb,
    pub selection_bg: Rgb,
    pub selection_fg: Rgb,
    pub cursor: Rgb,
    /// black, red, green, yellow, blue, magenta, cyan, white
    pub normal: [Rgb; 8],
    pub bright: [Rgb; 8],
}

#[derive(Debug)]
pub enum ExportError {
    InvalidToml(String),
    ThemeNotFound(String),
    Io(String),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportError::InvalidToml(e) => write!(f, "invalid colors.toml: {}", e),
            ExportError::ThemeNotFound(t) => write!(f, "theme '{}' not found (or has no colors.toml)", t),
            ExportError::Io(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for ExportError {}

pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// Linear blend: `t = 0` → `a`, `t = 1` → `b`.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

fn relative_luminance(c: Rgb) -> f32 {
    let ch = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Whichever of the two candidates reads better on top of `fill`.
pub fn on_color(fill: Rgb, a: Rgb, b: Rgb) -> Rgb {
    if contrast_ratio(fill, a) >= contrast_ratio(fill, b) { a } else { b }
}

pub fn resolve_colors(content: &str) -> Result<ResolvedColors, ExportError> {
    let parsed: toml::Value = toml::from_str(content).map_err(|e| ExportError::InvalidToml(e.to_string()))?;
    let mut map: BTreeMap<String, Rgb> = BTreeMap::new();
    let mut mode_light = false;
    if let Some(table) = parsed.as_table() {
        for (k, v) in table {
            if let Some(s) = v.as_str() {
                if k == "mode" {
                    mode_light = s.trim().eq_ignore_ascii_case("light");
                } else if let Some(c) = parse_hex_color(s) {
                    map.insert(k.clone(), c);
                }
            }
        }
    }

    let get = |keys: &[&str]| keys.iter().find_map(|k| map.get(*k).copied());

    let background = get(&["background", "color0"]).unwrap_or((24, 24, 37));
    let foreground = get(&["foreground", "color7"]).unwrap_or((205, 214, 244));

    let normal = [
        get(&["color0"]).unwrap_or(background),
        get(&["red", "color1"]).unwrap_or((243, 139, 168)),
        get(&["green", "color2"]).unwrap_or((166, 227, 161)),
        get(&["yellow", "color3"]).unwrap_or((249, 226, 175)),
        get(&["blue", "color4"]).unwrap_or((137, 180, 250)),
        get(&["magenta", "color5"]).unwrap_or((203, 166, 247)),
        get(&["cyan", "color6"]).unwrap_or((148, 226, 213)),
        get(&["color7"]).unwrap_or(foreground),
    ];

    let muted = get(&["muted", "color8"]).unwrap_or_else(|| mix(background, foreground, 0.4));
    let bright_foreground = get(&["bright_foreground", "light_foreground", "color15"]).unwrap_or(foreground);

    let bright = [
        get(&["color8", "muted"]).unwrap_or(muted),
        get(&["bright_red", "color9"]).unwrap_or(normal[1]),
        get(&["bright_green", "color10"]).unwrap_or(normal[2]),
        get(&["bright_yellow", "color11"]).unwrap_or(normal[3]),
        get(&["bright_blue", "color12"]).unwrap_or(normal[4]),
        get(&["bright_magenta", "color13"]).unwrap_or(normal[5]),
        get(&["bright_cyan", "color14"]).unwrap_or(normal[6]),
        get(&["color15", "bright_foreground"]).unwrap_or(bright_foreground),
    ];

    // Lift/lower surfaces toward the foreground (dark themes get lighter
    // containers, light themes get darker ones) when the theme doesn't say.
    let lighter_background = get(&["lighter_background"]).unwrap_or_else(|| mix(background, foreground, 0.08));
    let darker_background = get(&["darker_background", "dark_background"])
        .unwrap_or_else(|| mix(background, if mode_light { (255, 255, 255) } else { (0, 0, 0) }, 0.3));

    Ok(ResolvedColors {
        mode_light,
        background,
        foreground,
        accent: get(&["accent", "blue", "color4"]).unwrap_or(normal[4]),
        lighter_background,
        darker_background,
        dark_foreground: get(&["dark_foreground"]).unwrap_or_else(|| mix(foreground, background, 0.3)),
        bright_foreground,
        muted,
        selection_bg: get(&["selection_background", "selection"]).unwrap_or_else(|| mix(background, foreground, 0.2)),
        selection_fg: get(&["selection_foreground"]).unwrap_or(bright_foreground),
        cursor: get(&["cursor"]).unwrap_or(bright_foreground),
        normal,
        bright,
    })
}

fn ansi_object(colors: &[Rgb; 8]) -> Value {
    json!({
        "black": hex(colors[0]),
        "red": hex(colors[1]),
        "green": hex(colors[2]),
        "yellow": hex(colors[3]),
        "blue": hex(colors[4]),
        "magenta": hex(colors[5]),
        "cyan": hex(colors[6]),
        "white": hex(colors[7]),
    })
}

/// The palette variant (the 16 roles Noctalia reads + terminal colours).
pub fn build_variant(c: &ResolvedColors) -> Value {
    let on = |fill: Rgb| hex(on_color(fill, c.background, c.bright_foreground));

    let primary = c.accent;
    // Secondary must differ from primary to be useful; many themes set
    // accent = blue or accent = magenta.
    let secondary = if c.normal[4] != primary { c.normal[4] } else { c.normal[5] };
    let tertiary = c.normal[6];
    let error = c.normal[1];

    json!({
        "primary": hex(primary),
        "on_primary": on(primary),
        "secondary": hex(secondary),
        "on_secondary": on(secondary),
        "tertiary": hex(tertiary),
        "on_tertiary": on(tertiary),
        "error": hex(error),
        "on_error": on(error),
        "surface": hex(c.background),
        "on_surface": hex(c.foreground),
        "on_surface_variant": hex(c.dark_foreground),
        "surface_container": hex(c.lighter_background),
        "outline_variant": hex(c.selection_bg),
        "shadow": hex(c.darker_background),
        "hover": hex(tertiary),
        "on_hover": on(tertiary),
        "terminal": {
            "background": hex(c.background),
            "foreground": hex(c.foreground),
            "cursor": hex(c.cursor),
            "cursor_text": hex(c.background),
            "selection_bg": hex(c.selection_bg),
            "selection_fg": hex(c.selection_fg),
            "normal": ansi_object(&c.normal),
            "bright": ansi_object(&c.bright),
        }
    })
}

/// Full palette document. An Omarchy theme has a single mode, so the same
/// colours are written for both variants: the theme looks the same whatever
/// Noctalia's dark/light setting is.
pub fn build_palette(colors_toml: &str) -> Result<Value, ExportError> {
    let resolved = resolve_colors(colors_toml)?;
    let variant = build_variant(&resolved);
    Ok(json!({
        "version": 2,
        "base": "Omarchy",
        "dark": variant.clone(),
        "light": variant,
    }))
}

/// Locate `<search_path>/<theme_name>/colors.toml` (first match wins).
pub fn find_theme_colors(theme_name: &str, search_paths: &[PathBuf]) -> Option<PathBuf> {
    search_paths
        .iter()
        .map(|p| p.join(theme_name).join("colors.toml"))
        .find(|p| p.is_file())
}

/// Write `<out_dir>/<theme_name>.json` atomically and return its path.
pub fn export_palette(colors_path: &Path, theme_name: &str, out_dir: &Path) -> Result<PathBuf, ExportError> {
    let content = fs::read_to_string(colors_path)
        .map_err(|e| ExportError::Io(format!("cannot read {}: {}", colors_path.display(), e)))?;
    let palette = build_palette(&content)?;
    let body = serde_json::to_string_pretty(&palette).map_err(|e| ExportError::Io(e.to_string()))? + "\n";

    fs::create_dir_all(out_dir).map_err(|e| ExportError::Io(format!("cannot create {}: {}", out_dir.display(), e)))?;
    let target = out_dir.join(format!("{}.json", theme_name));
    let tmp = out_dir.join(format!(".{}.json.tmp-{}", theme_name, std::process::id()));
    fs::write(&tmp, body).map_err(|e| ExportError::Io(format!("cannot write {}: {}", tmp.display(), e)))?;
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        ExportError::Io(format!("cannot write {}: {}", target.display(), e))
    })?;
    Ok(target)
}

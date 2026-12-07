use std::fs;
use std::path::PathBuf;
use crate::theme::colors::parse_hex_color;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemPalette {
    pub background: (u8, u8, u8),
    pub darker_background: (u8, u8, u8),
    pub lighter_background: (u8, u8, u8),
    pub foreground: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    pub selection: (u8, u8, u8),
    pub muted: (u8, u8, u8),
    pub red: (u8, u8, u8),
    pub green: (u8, u8, u8),
}

impl Default for SystemPalette {
    fn default() -> Self {
        Self {
            background: (24, 24, 37),
            darker_background: (17, 17, 27),
            lighter_background: (30, 30, 46),
            foreground: (205, 214, 244),
            accent: (137, 180, 250),
            selection: (49, 50, 68),
            muted: (147, 153, 178),
            red: (243, 139, 168),
            green: (166, 227, 161),
        }
    }
}

impl SystemPalette {
    pub fn parse_toml(content: &str) -> Self {
        let mut palette = Self::default();
        let parsed: toml::Value = match content.parse() {
            Ok(v) => v,
            Err(_) => return palette,
        };

        if let Some(table) = parsed.as_table() {
            if let Some(val) = table.get("background").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.background = c;
                }
            }
            if let Some(val) = table.get("darker_background").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.darker_background = c;
                }
            } else {
                palette.darker_background = palette.background;
            }
            if let Some(val) = table.get("lighter_background").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.lighter_background = c;
                }
            } else {
                palette.lighter_background = palette.background;
            }
            if let Some(val) = table.get("foreground").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.foreground = c;
                }
            }
            if let Some(val) = table.get("accent").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.accent = c;
                }
            }
            if let Some(val) = table.get("selection").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.selection = c;
                }
            }
            if let Some(val) = table.get("muted").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.muted = c;
                }
            }
            if let Some(val) = table.get("red").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.red = c;
                }
            }
            if let Some(val) = table.get("green").and_then(|v| v.as_str()) {
                if let Some(c) = parse_hex_color(val) {
                    palette.green = c;
                }
            }
        }

        palette
    }

    pub fn load_current() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let current_theme_colors = PathBuf::from(&home)
            .join(".local/state/omarchy/current/theme/colors.toml");

        if let Ok(content) = fs::read_to_string(&current_theme_colors) {
            return Self::parse_toml(&content);
        }

        Self::default()
    }
}

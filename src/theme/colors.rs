use std::collections::BTreeMap;
use crate::theme::model::ThemeColors;

#[derive(Debug)]
pub enum ColorsParseError {
    InvalidToml(String),
}

impl std::fmt::Display for ColorsParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ColorsParseError::InvalidToml(err) => write!(f, "Invalid TOML: {}", err),
        }
    }
}

impl std::error::Error for ColorsParseError {}

pub fn parse_hex_color(hex: &str) -> Option<(u8, u8, u8)> {
    let hex = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some((r, g, b))
    } else if hex.len() == 3 {
        let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
        let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
        let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
        Some((r, g, b))
    } else {
        None
    }
}

pub fn parse_colors_toml(content: &str) -> Result<ThemeColors, ColorsParseError> {
    let parsed: toml::Value = match toml::from_str(content) {
        Ok(v) => v,
        Err(e) => return Err(ColorsParseError::InvalidToml(e.to_string())),
    };

    let table = match parsed.as_table() {
        Some(t) => t,
        None => return Ok(ThemeColors::default()),
    };

    let mut map: BTreeMap<String, (u8, u8, u8)> = BTreeMap::new();
    for (k, v) in table {
        if let Some(s) = v.as_str() {
            if let Some(color) = parse_hex_color(s) {
                map.insert(k.clone(), color);
            }
        }
    }

    let defaults = ThemeColors::default();

    let background = map.get("background")
        .or_else(|| map.get("dark_background"))
        .copied()
        .unwrap_or(defaults.background);

    let foreground = map.get("foreground")
        .or_else(|| map.get("bright_foreground"))
        .copied()
        .unwrap_or(defaults.foreground);

    let primary = map.get("primary")
        .or_else(|| map.get("accent"))
        .or_else(|| map.get("blue"))
        .copied()
        .unwrap_or(defaults.primary);

    let secondary = map.get("secondary")
        .or_else(|| map.get("magenta"))
        .or_else(|| map.get("selection"))
        .or_else(|| map.get("cyan"))
        .copied()
        .unwrap_or(defaults.secondary);

    // Extract accent colors
    let mut accents = Vec::new();
    // 1. check explicit accent1, accent2...
    for i in 1..=10 {
        let key = format!("accent{}", i);
        if let Some(&color) = map.get(&key) {
            accents.push(color);
        }
    }

    // 2. if no numbered accents, collect color keys: red, green, yellow, blue, magenta, cyan, orange
    if accents.is_empty() {
        let candidate_keys = ["red", "orange", "yellow", "green", "cyan", "blue", "magenta"];
        for key in candidate_keys {
            if let Some(&color) = map.get(key) {
                if !accents.contains(&color) {
                    accents.push(color);
                }
            }
        }
    }

    if accents.is_empty() {
        accents = defaults.accents;
    }

    Ok(ThemeColors {
        background,
        foreground,
        primary,
        secondary,
        accents,
    })
}

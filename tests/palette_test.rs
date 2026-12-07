use omarchy_theme_manager::theme::palette::SystemPalette;

#[test]
fn test_load_system_palette_from_toml() {
    let toml_content = r##"
mode = "dark"
accent = "#43d68c"
selection = "#1d3328"
muted = "#4a6657"
background = "#0a1210"
foreground = "#b5c9b8"
"##;
    let palette = SystemPalette::parse_toml(toml_content);
    assert_eq!(palette.background, (10, 18, 16));
    assert_eq!(palette.foreground, (181, 201, 184));
    assert_eq!(palette.accent, (67, 214, 140));
    assert_eq!(palette.selection, (29, 51, 40));
    assert_eq!(palette.muted, (74, 102, 87));
}

#[test]
fn test_system_palette_fallback_when_empty() {
    let palette = SystemPalette::parse_toml("");
    // Fallbacks
    assert_eq!(palette.background, (24, 24, 37));
    assert_eq!(palette.accent, (137, 180, 250));
}

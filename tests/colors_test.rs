use omarchy_theme_manager::theme::colors::parse_colors_toml;

#[test]
fn test_parse_valid_colors_toml() {
    let toml_sample = r##"
        background = "#1e1e2e"
        foreground = "#cdd6f4"
        primary = "#89b4fa"
        secondary = "#f5c2e7"
        accent1 = "#f38ba8"
        accent2 = "#a6e3a1"
    "##;
    let colors = parse_colors_toml(toml_sample).expect("Should parse valid colors");
    assert_eq!(colors.background, (30, 30, 46));
    assert_eq!(colors.foreground, (205, 214, 244));
    assert_eq!(colors.primary, (137, 180, 250));
    assert_eq!(colors.secondary, (245, 194, 231));
    assert_eq!(colors.accents.len(), 2);
    assert_eq!(colors.accents[0], (243, 139, 168));
    assert_eq!(colors.accents[1], (166, 227, 161));
}

#[test]
fn test_parse_colors_toml_fallback_on_missing_fields() {
    let invalid_sample = "other = 123";
    let colors = parse_colors_toml(invalid_sample).expect("Should fallback gracefully");
    assert_eq!(colors.background, (24, 24, 37)); // Default dark fallback
}

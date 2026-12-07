use std::fs;
use tempfile::TempDir;
use theme_manager::theme::noctalia::{
    build_palette, contrast_ratio, export_palette, find_theme_colors, resolve_colors,
};

// Trimmed copy of a real Omarchy theme (named-key dialect).
const NAMED: &str = r##"
mode = "dark"
accent = "#a97cf5"
selection = "#2a1f3d"
muted = "#5f4f78"
background = "#0e0a14"
darker_background = "#050308"
lighter_background = "#1a1424"
foreground = "#c5b9d6"
dark_foreground = "#8a7aa6"
bright_foreground = "#efe9f7"
red = "#e0566a"
yellow = "#d4c15a"
green = "#7ee06a"
cyan = "#5fd6c9"
blue = "#6f8ff0"
magenta = "#a97cf5"
bright_red = "#f5768a"
bright_yellow = "#ead877"
bright_green = "#9ff08c"
bright_cyan = "#84e6dc"
bright_blue = "#8fa8f5"
bright_magenta = "#c89bff"
hyprland_active_border = "rgb(c89bff) rgb(a97cf5) 45deg"
"##;

const LEGACY: &str = r##"
accent = "#7aa2f7"
cursor = "#c0caf5"
foreground = "#a9b1d6"
background = "#1a1b26"
selection_foreground = "#c0caf5"
selection_background = "#7aa2f7"
color0 = "#32344a"
color1 = "#f7768e"
color2 = "#9ece6a"
color3 = "#e0af68"
color4 = "#7aa2f7"
color5 = "#ad8ee6"
color6 = "#449dab"
color7 = "#787c99"
color8 = "#444b6a"
color9 = "#ff7a93"
color10 = "#b9f27c"
color11 = "#ff9e64"
color12 = "#7da6ff"
color13 = "#bb9af7"
color14 = "#0db9d7"
color15 = "#acb0d0"
"##;

const ROLES: [&str; 16] = [
    "primary", "on_primary", "secondary", "on_secondary", "tertiary", "on_tertiary",
    "error", "on_error", "surface", "on_surface", "on_surface_variant",
    "surface_container", "outline_variant", "shadow", "hover", "on_hover",
];

#[test]
fn named_theme_maps_like_omarchy_templates() {
    let p = build_palette(NAMED).unwrap();
    assert_eq!(p["version"], 2);
    let d = &p["dark"];
    for role in ROLES {
        assert!(d[role].as_str().unwrap().starts_with('#'), "missing role {}", role);
    }
    assert_eq!(d["primary"], "#a97cf5");
    assert_eq!(d["surface"], "#0e0a14");
    assert_eq!(d["on_surface"], "#c5b9d6");
    assert_eq!(d["surface_container"], "#1a1424");
    assert_eq!(d["outline_variant"], "#2a1f3d");
    assert_eq!(d["error"], "#e0566a");
    // accent == magenta, so secondary must fall on blue instead of duplicating primary
    assert_eq!(d["secondary"], "#6f8ff0");

    // Same ANSI mapping as Omarchy's alacritty.toml.tpl
    let t = &d["terminal"];
    assert_eq!(t["normal"]["black"], "#0e0a14");
    assert_eq!(t["normal"]["white"], "#c5b9d6");
    assert_eq!(t["bright"]["black"], "#5f4f78");
    assert_eq!(t["bright"]["white"], "#efe9f7");
    assert_eq!(t["bright"]["red"], "#f5768a");
    assert_eq!(t["selection_bg"], "#2a1f3d");
    assert_eq!(t["cursor"], "#efe9f7");

    assert_eq!(p["dark"], p["light"]);
}

#[test]
fn legacy_ansi_theme_is_supported() {
    let p = build_palette(LEGACY).unwrap();
    let t = &p["dark"]["terminal"];
    assert_eq!(t["normal"]["black"], "#32344a");
    assert_eq!(t["normal"]["white"], "#787c99");
    assert_eq!(t["bright"]["black"], "#444b6a");
    assert_eq!(t["bright"]["white"], "#acb0d0");
    assert_eq!(t["selection_bg"], "#7aa2f7");
    assert_eq!(p["dark"]["error"], "#f7768e");
    // accent == color4 → secondary falls back to color5
    assert_eq!(p["dark"]["secondary"], "#ad8ee6");
}

#[test]
fn on_colors_are_readable() {
    let c = resolve_colors(NAMED).unwrap();
    let p = build_palette(NAMED).unwrap();
    let parse = |v: &serde_json::Value| theme_manager::theme::colors::parse_hex_color(v.as_str().unwrap()).unwrap();
    for (fill, on) in [("primary", "on_primary"), ("error", "on_error"), ("hover", "on_hover")] {
        let ratio = contrast_ratio(parse(&p["dark"][fill]), parse(&p["dark"][on]));
        assert!(ratio >= 3.0, "{} on {} contrast {:.2}", on, fill, ratio);
    }
    assert!(!c.mode_light);
}

#[test]
fn light_theme_and_minimal_input() {
    let c = resolve_colors("mode = \"light\"\nbackground = \"#ffffff\"\nforeground = \"#222222\"\n").unwrap();
    assert!(c.mode_light);
    // Derived containers stay close to the background, not inverted.
    assert!(contrast_ratio(c.lighter_background, c.background) < 1.5);
    assert!(build_palette("").is_ok());
}

#[test]
fn invalid_toml_is_an_error() {
    assert!(build_palette("accent = ").is_err());
}

#[test]
fn export_writes_json_file() {
    let temp = TempDir::new().unwrap();
    let themes = temp.path().join("themes");
    fs::create_dir_all(themes.join("cthulhu")).unwrap();
    fs::write(themes.join("cthulhu/colors.toml"), NAMED).unwrap();

    let colors = find_theme_colors("cthulhu", &[temp.path().join("missing"), themes.clone()]).unwrap();
    assert!(find_theme_colors("nope", &[themes]).is_none());

    let out = temp.path().join("noctalia/palettes");
    let path = export_palette(&colors, "cthulhu", &out).unwrap();
    assert_eq!(path, out.join("cthulhu.json"));

    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(v["dark"]["primary"], "#a97cf5");
    assert_eq!(fs::read_dir(&out).unwrap().count(), 1, "temp file left behind");
}

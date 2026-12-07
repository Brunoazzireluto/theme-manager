use std::fs;
use tempfile::TempDir;
use omarchy_theme_manager::theme::scanner::{scan_themes, scan_wallpapers};

#[test]
fn test_scan_themes_discovers_theme_and_preview() {
    let temp = TempDir::new().unwrap();
    let theme_dir = temp.path().join("tokyo-night");
    fs::create_dir_all(&theme_dir).unwrap();
    fs::write(theme_dir.join("colors.toml"), "background = \"#1a1b26\"\n").unwrap();
    fs::write(theme_dir.join("preview.png"), b"fake_png").unwrap();

    let themes = scan_themes(&[temp.path().to_path_buf()], Some("tokyo-night"));
    assert_eq!(themes.len(), 1);
    assert_eq!(themes[0].name, "tokyo-night");
    assert!(themes[0].is_current);
    assert!(themes[0].preview_path.is_some());
}

#[test]
fn test_scan_wallpapers_discovers_backgrounds() {
    let temp = TempDir::new().unwrap();
    let theme_dir = temp.path().join("tokyo-night");
    let bg_dir = theme_dir.join("backgrounds");
    fs::create_dir_all(&bg_dir).unwrap();
    let wp1 = bg_dir.join("01-neon.jpg");
    let wp2 = bg_dir.join("02-city.png");
    fs::write(&wp1, b"jpg").unwrap();
    fs::write(&wp2, b"png").unwrap();

    let themes = scan_themes(&[temp.path().to_path_buf()], Some("tokyo-night"));
    let wallpapers = scan_wallpapers(&themes[0], |p| p == wp1);
    assert_eq!(wallpapers.len(), 2);
    let current_wp = wallpapers.iter().find(|w| w.is_current).expect("should have current");
    assert_eq!(current_wp.path, wp1);
}

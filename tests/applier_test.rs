use std::path::Path;
use omarchy_theme_manager::theme::applier::{build_theme_command, build_wallpaper_command, ApplyTier};

#[test]
fn test_build_theme_command_for_omarchy_tier() {
    let (cmd, args) = build_theme_command("tokyo-night", ApplyTier::Omarchy);
    assert_eq!(cmd, "omarchy-theme-set");
    assert_eq!(args, vec!["tokyo-night"]);
}

#[test]
fn test_build_theme_command_for_fedora_tier() {
    let (cmd, args) = build_theme_command("tokyo-night", ApplyTier::Fedora);
    assert_eq!(cmd, "theme-set");
    assert_eq!(args, vec!["tokyo-night"]);
}

#[test]
fn test_build_wallpaper_command_for_omarchy_tier() {
    let path = Path::new("/some/wall.png");
    let (cmd, args) = build_wallpaper_command(path, ApplyTier::Omarchy);
    assert_eq!(cmd, "omarchy-theme-bg-set");
    assert_eq!(args, vec!["/some/wall.png"]);
}

#[test]
fn test_build_wallpaper_command_for_fedora_tier() {
    let path = Path::new("/some/wall.png");
    let (cmd, args) = build_wallpaper_command(path, ApplyTier::Fedora);
    assert_eq!(cmd, "wallpaper-set");
    assert_eq!(args, vec!["/some/wall.png"]);
}

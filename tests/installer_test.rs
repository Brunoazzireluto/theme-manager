use std::fs;
use tempfile::TempDir;
use omarchy_theme_manager::theme::installer::{extract_theme_name, validate_theme_name, sanitize_installed_theme};

#[test]
fn test_extract_theme_name_from_git_urls() {
    assert_eq!(extract_theme_name("https://github.com/foo/omarchy-nord.git"), Some("nord".to_string()));
    assert_eq!(extract_theme_name("https://github.com/foo/catppuccin-theme"), Some("catppuccin".to_string()));
    assert_eq!(extract_theme_name("git@github.com:foo/dracula.git"), Some("dracula".to_string()));
}

#[test]
fn test_validate_theme_name_rejects_dangerous_paths() {
    assert!(!validate_theme_name("../etc"));
    assert!(!validate_theme_name("foo/bar"));
    assert!(!validate_theme_name(".hidden"));
    assert!(!validate_theme_name("-flag"));
    assert!(validate_theme_name("tokyo-night_v2"));
    assert!(validate_theme_name("gruvbox.dark"));
}

#[test]
fn test_validate_git_url_security() {
    use omarchy_theme_manager::theme::installer::validate_git_url;

    assert!(validate_git_url("https://github.com/foo/bar.git"));
    assert!(validate_git_url("http://gitlab.com/foo/bar"));
    assert!(validate_git_url("git@github.com:foo/bar.git"));
    assert!(validate_git_url("ssh://git@github.com/foo/bar.git"));

    // Dangerous / malicious URLs
    assert!(!validate_git_url("ext::sh -c touch% /tmp/pwned"));
    assert!(!validate_git_url("file:///etc/passwd"));
    assert!(!validate_git_url("--upload-pack=touch /tmp/pwned"));
    assert!(!validate_git_url(""));
}

#[test]
fn test_sanitize_installed_theme_removes_dangerous_files_recursively() {
    let temp = TempDir::new().unwrap();
    let theme_dir = temp.path().join("my-theme");
    let nested_dir = theme_dir.join("sub/scripts");
    fs::create_dir_all(&nested_dir).unwrap();
    
    // safe files
    fs::write(theme_dir.join("colors.toml"), "background = \"#000\"\n").unwrap();
    fs::write(theme_dir.join("preview.png"), b"png").unwrap();

    // unsafe files in root and nested subdirectories
    fs::write(theme_dir.join("hyprland.lua"), b"exec(...)").unwrap();
    fs::write(theme_dir.join("vscode.json"), b"{}").unwrap();
    fs::write(nested_dir.join("helper.lua"), b"exec(...)").unwrap();
    fs::write(nested_dir.join("alacritty.toml"), b"foo").unwrap();

    let removed = sanitize_installed_theme(&theme_dir);
    assert!(removed.contains(&"hyprland.lua".to_string()));
    assert!(removed.contains(&"vscode.json".to_string()));
    assert!(removed.contains(&"helper.lua".to_string()));
    assert!(removed.contains(&"alacritty.toml".to_string()));

    assert!(!theme_dir.join("hyprland.lua").exists());
    assert!(!nested_dir.join("helper.lua").exists());
    assert!(!nested_dir.join("alacritty.toml").exists());
    assert!(theme_dir.join("colors.toml").exists());
}

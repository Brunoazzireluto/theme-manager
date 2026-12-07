use std::fs;
use tempfile::TempDir;
use theme_manager::theme::installer::{extract_theme_name, validate_theme_name, sanitize_installed_theme};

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
    use theme_manager::theme::installer::validate_git_url;

    assert!(validate_git_url("https://github.com/foo/bar.git"));
    assert!(validate_git_url("git@github.com:foo/bar.git"));
    assert!(validate_git_url("ssh://git@github.com/foo/bar.git"));

    // Dangerous / malicious URLs
    assert!(!validate_git_url("ext::sh -c touch% /tmp/pwned"));
    assert!(!validate_git_url("file:///etc/passwd"));
    assert!(!validate_git_url("--upload-pack=touch /tmp/pwned"));
    assert!(!validate_git_url(""));
    // Unauthenticated transport is refused
    assert!(!validate_git_url("http://gitlab.com/foo/bar"));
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

mod atomic_install {
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;
    use theme_manager::theme::installer::install_theme_with;

    const URL: &str = "https://github.com/foo/omarchy-nord.git";

    fn existing_theme(themes: &Path) {
        let dir = themes.join("nord");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("colors.toml"), "accent = \"#111111\"\n").unwrap();
    }

    fn no_leftovers(themes: &Path) {
        let hidden: Vec<_> = fs::read_dir(themes)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
            .collect();
        assert!(hidden.is_empty(), "staging/backup dirs left behind: {:?}", hidden);
    }

    #[test]
    fn failed_clone_keeps_existing_theme() {
        let temp = TempDir::new().unwrap();
        existing_theme(temp.path());

        let res = install_theme_with(URL, "nord", temp.path(), |_, dest| {
            fs::create_dir_all(dest).unwrap(); // partial clone
            Err("network down".to_string())
        });

        assert!(res.is_err());
        let kept = fs::read_to_string(temp.path().join("nord/colors.toml")).unwrap();
        assert!(kept.contains("#111111"));
        no_leftovers(temp.path());
    }

    #[test]
    fn repo_without_colors_toml_is_rejected_and_existing_kept() {
        let temp = TempDir::new().unwrap();
        existing_theme(temp.path());

        let res = install_theme_with(URL, "nord", temp.path(), |_, dest| {
            fs::create_dir_all(dest).unwrap();
            fs::write(dest.join("README.md"), "not a theme").unwrap();
            Ok(())
        });

        assert!(res.unwrap_err().contains("colors.toml"));
        assert!(temp.path().join("nord/colors.toml").is_file());
        no_leftovers(temp.path());
    }

    #[test]
    fn successful_clone_replaces_theme_and_sanitizes() {
        let temp = TempDir::new().unwrap();
        existing_theme(temp.path());

        let path = install_theme_with(URL, "nord", temp.path(), |_, dest| {
            fs::create_dir_all(dest).unwrap();
            fs::write(dest.join("colors.toml"), "accent = \"#222222\"\n").unwrap();
            fs::write(dest.join("hyprland.lua"), "os.execute('x')").unwrap();
            Ok(())
        })
        .unwrap();

        assert_eq!(path, temp.path().join("nord"));
        assert!(fs::read_to_string(path.join("colors.toml")).unwrap().contains("#222222"));
        assert!(!path.join("hyprland.lua").exists());
        no_leftovers(temp.path());
    }

    #[test]
    fn invalid_url_never_calls_clone() {
        let temp = TempDir::new().unwrap();
        let res = install_theme_with("http://example.com/x.git", "x", temp.path(), |_, _| {
            panic!("clone must not run for an insecure URL")
        });
        assert!(res.is_err());
    }
}

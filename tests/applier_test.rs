use std::path::Path;
use theme_manager::theme::applier::{build_theme_command, build_wallpaper_command, ApplyTier};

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

mod backend_and_hooks {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use tempfile::TempDir;
    use theme_manager::theme::applier::{build_reporting_command, list_executable_hooks, parse_backend, ApplyTier};

    #[test]
    fn parse_backend_values() {
        assert_eq!(parse_backend("omarchy"), Some(ApplyTier::Omarchy));
        assert_eq!(parse_backend(" Fedora "), Some(ApplyTier::Fedora));
        assert_eq!(parse_backend("standalone"), Some(ApplyTier::StandaloneFallback));
        assert_eq!(parse_backend("arch"), None);
        assert_eq!(parse_backend(""), None);
    }

    #[test]
    fn hooks_are_sorted_and_only_executable() {
        let temp = TempDir::new().unwrap();
        let mk = |name: &str, mode: u32| {
            let p = temp.path().join(name);
            fs::write(&p, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(mode)).unwrap();
        };
        mk("20-second", 0o755);
        mk("10-first", 0o700);
        mk("15-not-executable", 0o644);
        fs::create_dir(temp.path().join("05-a-directory")).unwrap();

        let names: Vec<String> = list_executable_hooks(temp.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["10-first", "20-second"]);
    }

    #[test]
    fn missing_hook_dir_is_empty() {
        assert!(list_executable_hooks(std::path::Path::new("/nonexistent/theme-set.d")).is_empty());
    }

    #[test]
    fn reporting_wrapper_passes_args_verbatim_and_keeps_exit_code() {
        // An argument full of shell metacharacters must reach the command untouched.
        let tricky = "a b; echo pwned $(id) `x`".to_string();
        let (sh, args) = build_reporting_command("printf", &["%s".to_string(), tricky.clone()]);
        let out = Command::new(&sh).args(&args).output().unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout), tricky);

        let (sh, args) = build_reporting_command("sh", &["-c".to_string(), "exit 3".to_string()]);
        let status = Command::new(&sh).args(&args).env("PATH", "/usr/bin:/bin").env_remove("DBUS_SESSION_BUS_ADDRESS").status().unwrap();
        assert_eq!(status.code(), Some(3));
    }
}

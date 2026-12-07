use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyTier {
    Omarchy,
    Fedora,
    StandaloneFallback,
}

pub fn command_in_path(cmd: &str) -> bool {
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in path_var.split(':') {
            let full_path = Path::new(dir).join(cmd);
            if full_path.is_file() {
                return true;
            }
        }
    }
    false
}

pub fn detect_apply_tier() -> ApplyTier {
    if command_in_path("omarchy-theme-set") {
        ApplyTier::Omarchy
    } else if command_in_path("theme-set") {
        ApplyTier::Fedora
    } else {
        ApplyTier::StandaloneFallback
    }
}

pub fn build_theme_command(theme_name: &str, tier: ApplyTier) -> (String, Vec<String>) {
    match tier {
        ApplyTier::Omarchy => ("omarchy-theme-set".to_string(), vec![theme_name.to_string()]),
        ApplyTier::Fedora => ("theme-set".to_string(), vec![theme_name.to_string()]),
        ApplyTier::StandaloneFallback => ("theme-set".to_string(), vec![theme_name.to_string()]),
    }
}

pub fn build_wallpaper_command(wallpaper_path: &Path, tier: ApplyTier) -> (String, Vec<String>) {
    let path_str = wallpaper_path.to_string_lossy().to_string();
    match tier {
        ApplyTier::Omarchy => ("omarchy-theme-bg-set".to_string(), vec![path_str]),
        ApplyTier::Fedora => ("wallpaper-set".to_string(), vec![path_str]),
        ApplyTier::StandaloneFallback => {
            if command_in_path("swww") {
                ("swww".to_string(), vec!["img".to_string(), path_str])
            } else if command_in_path("hyprctl") {
                ("hyprctl".to_string(), vec!["hyprpaper".to_string(), "wallpaper".to_string(), format!(",{}", path_str)])
            } else {
                ("wallpaper-set".to_string(), vec![path_str])
            }
        }
    }
}

pub fn apply_theme(theme_name: &str) -> std::io::Result<()> {
    let tier = detect_apply_tier();
    match tier {
        ApplyTier::Omarchy | ApplyTier::Fedora => {
            let (cmd, args) = build_theme_command(theme_name, tier);
            spawn_detached(&cmd, &args)?;
        }
        ApplyTier::StandaloneFallback => {
            // Update symlinks and state
            if let Some(home) = directories::BaseDirs::new() {
                let state_dir = home.home_dir().join(".local/state/omarchy/current");
                fs::create_dir_all(&state_dir)?;
                fs::write(state_dir.join("theme.name"), theme_name)?;

                // Look for theme directory to symlink
                let search_dirs = [
                    home.home_dir().join(".config/omarchy/themes").join(theme_name),
                    home.home_dir().join(".config/omarchy-fedora/themes").join(theme_name),
                    PathBuf::from("/usr/share/omarchy/themes").join(theme_name),
                ];
                for dir in search_dirs {
                    if dir.is_dir() {
                        let link_path = state_dir.join("theme");
                        let _ = fs::remove_file(&link_path);
                        let _ = symlink(&dir, &link_path);
                        break;
                    }
                }

                // Run hooks in theme-set.d
                let hook_dirs = [
                    home.home_dir().join(".config/omarchy/hooks/theme-set.d"),
                    home.home_dir().join(".config/omarchy-fedora/hooks/theme-set.d"),
                ];
                for hook_dir in hook_dirs {
                    if hook_dir.is_dir() {
                        if let Ok(entries) = fs::read_dir(hook_dir) {
                            for entry in entries.filter_map(|e| e.ok()) {
                                let hook_file = entry.path();
                                if hook_file.is_file() {
                                    let _ = spawn_detached(
                                        &hook_file.to_string_lossy(),
                                        &[theme_name.to_string()],
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn apply_wallpaper(wallpaper_path: &Path) -> std::io::Result<()> {
    let tier = detect_apply_tier();
    let (cmd, args) = build_wallpaper_command(wallpaper_path, tier);
    
    // Also update current/background link if in standalone fallback
    if tier == ApplyTier::StandaloneFallback {
        if let Some(home) = directories::BaseDirs::new() {
            let state_dir = home.home_dir().join(".local/state/omarchy/current");
            fs::create_dir_all(&state_dir)?;
            let link_path = state_dir.join("background");
            let _ = fs::remove_file(&link_path);
            let _ = symlink(wallpaper_path, &link_path);
        }
    }

    spawn_detached(&cmd, &args)?;
    Ok(())
}

fn spawn_detached(cmd: &str, args: &[String]) -> std::io::Result<()> {
    let mut command = Command::new(cmd);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    command.spawn()?;
    Ok(())
}

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyTier {
    Omarchy,
    Fedora,
    StandaloneFallback,
}

/// Env var that forces a backend instead of auto-detecting it from `PATH`.
/// Accepted values: `omarchy`, `fedora`, `standalone`.
pub const BACKEND_ENV: &str = "THEME_MANAGER_BACKEND";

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

pub fn parse_backend(value: &str) -> Option<ApplyTier> {
    match value.trim().to_lowercase().as_str() {
        "omarchy" => Some(ApplyTier::Omarchy),
        "fedora" => Some(ApplyTier::Fedora),
        "standalone" | "fallback" => Some(ApplyTier::StandaloneFallback),
        _ => None,
    }
}

pub fn detect_apply_tier() -> ApplyTier {
    if let Some(tier) = std::env::var(BACKEND_ENV).ok().as_deref().and_then(parse_backend) {
        return tier;
    }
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
            spawn_detached_reporting(&cmd, &args)?;
        }
        ApplyTier::StandaloneFallback => {
            let home = directories::BaseDirs::new()
                .map(|b| b.home_dir().to_path_buf())
                .ok_or_else(|| std::io::Error::other("cannot resolve home directory"))?;
            let state_dir = paths::state_dir();
            fs::create_dir_all(&state_dir)?;
            fs::write(state_dir.join("theme.name"), theme_name)?;

            let search_dirs = [
                home.join(".config/omarchy/themes").join(theme_name),
                home.join(".config/omarchy-fedora/themes").join(theme_name),
                PathBuf::from("/usr/share/omarchy/themes").join(theme_name),
            ];
            if let Some(dir) = search_dirs.iter().find(|d| d.is_dir()) {
                replace_symlink(dir, &state_dir.join("theme"))?;
            }

            let hook_dirs = [
                home.join(".config/omarchy/hooks/theme-set.d"),
                home.join(".config/omarchy-fedora/hooks/theme-set.d"),
            ];
            for hook_dir in hook_dirs {
                for hook in list_executable_hooks(&hook_dir) {
                    spawn_detached_reporting(&hook.to_string_lossy(), &[theme_name.to_string()])?;
                }
            }
        }
    }
    Ok(())
}

pub fn apply_wallpaper(wallpaper_path: &Path) -> std::io::Result<()> {
    let tier = detect_apply_tier();
    let (cmd, args) = build_wallpaper_command(wallpaper_path, tier);

    if tier == ApplyTier::StandaloneFallback {
        let state_dir = paths::state_dir();
        fs::create_dir_all(&state_dir)?;
        replace_symlink(wallpaper_path, &state_dir.join("background"))?;
    }

    spawn_detached_reporting(&cmd, &args)?;
    Ok(())
}

/// Executable regular files in `dir`, sorted by name so hooks run in a
/// predictable order (`10-foo`, `20-bar`, ...). Missing dir → empty list.
pub fn list_executable_hooks(dir: &Path) -> Vec<PathBuf> {
    let mut hooks: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                fs::metadata(p)
                    .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    hooks.sort();
    hooks
}

fn replace_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    match fs::remove_file(link) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    symlink(target, link)
}

/// Show a desktop notification; silently does nothing if `notify-send` is missing.
pub fn notify_error(message: &str) {
    eprintln!("theme-manager: {}", message);
    let _ = Command::new("notify-send")
        .args(["-u", "critical", "-a", "Theme Manager", "Theme Manager", message])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Shell script used to run a command detached while still reporting a
/// non-zero exit through `notify-send` (the overlay has already closed by then).
/// Arguments are passed positionally, never interpolated into the script.
const REPORTING_WRAPPER: &str = r#""$@" || { code=$?; command -v notify-send >/dev/null 2>&1 && notify-send -u critical -a "Theme Manager" "Theme Manager" "Falha ao executar $1 (código $code)"; exit $code; }"#;

pub fn build_reporting_command(cmd: &str, args: &[String]) -> (String, Vec<String>) {
    let mut full = vec![
        "-c".to_string(),
        REPORTING_WRAPPER.to_string(),
        "theme-manager".to_string(),
        cmd.to_string(),
    ];
    full.extend(args.iter().cloned());
    ("sh".to_string(), full)
}

fn spawn_detached_reporting(cmd: &str, args: &[String]) -> std::io::Result<()> {
    let (sh, sh_args) = build_reporting_command(cmd, args);
    let mut command = Command::new(sh);
    command
        .args(sh_args)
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

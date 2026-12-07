use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use regex::Regex;

const DENIED_FILE_NAMES: &[&str] = &[
    "alacritty.toml",
    "foot.ini",
    "ghostty.conf",
    "kitty.conf",
    "vscode.json",
];

pub fn validate_git_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') || trimmed.contains(' ') || trimmed.contains('\n') || trimmed.contains('\r') {
        return false;
    }

    // Plain http:// is rejected: a theme is fetched code + assets, so the
    // transport must be authenticated (https or ssh).
    trimmed.starts_with("https://")
        || trimmed.starts_with("ssh://")
        || (trimmed.starts_with("git@") && trimmed.contains(':'))
}

pub fn extract_theme_name(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Strip trailing .git
    let s = trimmed.strip_suffix(".git").unwrap_or(trimmed);
    
    // Extract last segment after '/' or ':'
    let segment = s.split(['/', ':']).next_back()?;
    if segment.is_empty() {
        return None;
    }

    // Strip prefix omarchy- and suffix -theme
    let mut name = segment.to_lowercase();
    if let Some(stripped) = name.strip_prefix("omarchy-") {
        name = stripped.to_string();
    }
    if let Some(stripped) = name.strip_suffix("-theme") {
        name = stripped.to_string();
    }

    if validate_theme_name(&name) {
        Some(name)
    } else {
        None
    }
}

pub fn validate_theme_name(name: &str) -> bool {
    if name.is_empty() || name.starts_with('.') || name.starts_with('-') || name.contains('/') || name.contains('\\') || name.contains("..") {
        return false;
    }
    let re = Regex::new(r"^[a-z0-9_][a-z0-9._+-]*$").unwrap();
    re.is_match(name)
}

pub fn sanitize_installed_theme(theme_path: &Path) -> Vec<String> {
    let mut removed = Vec::new();
    sanitize_dir_recursive(theme_path, &mut removed);
    removed
}

fn sanitize_dir_recursive(dir: &Path, removed: &mut Vec<String>) {
    if !dir.is_dir() {
        return;
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                sanitize_dir_recursive(&path, removed);
            } else if path.is_file() {
                let file_name = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_lowercase(),
                    None => continue,
                };

                let is_denied_name = DENIED_FILE_NAMES.contains(&file_name.as_str());
                let is_lua = file_name.ends_with(".lua");

                if is_denied_name || is_lua {
                    if fs::remove_file(&path).is_ok() {
                        removed.push(file_name);
                    }
                }
            }
        }
    }
}

pub fn default_user_themes_dir() -> PathBuf {
    if let Some(home) = directories::BaseDirs::new() {
        let omarchy_themes = home.home_dir().join(".config/omarchy/themes");
        if omarchy_themes.exists() {
            return omarchy_themes;
        }
        let fedora_themes = home.home_dir().join(".config/omarchy-fedora/themes");
        if fedora_themes.exists() {
            return fedora_themes;
        }
        return home.home_dir().join(".config/omarchy/themes");
    }
    PathBuf::from("/tmp")
}

/// Clone `url` into `themes_dir/<target_name>`.
///
/// The clone goes into a hidden staging dir first; the existing theme (if any)
/// is only replaced once the clone succeeded, the theme was sanitized and it
/// contains a `colors.toml`. Any failure leaves the previous theme untouched.
pub fn install_theme_from_git(url: &str, target_name: &str, themes_dir: &Path) -> Result<PathBuf, String> {
    install_theme_with(url, target_name, themes_dir, git_clone)
}

fn git_clone(url: &str, dest: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .args(["-c", "protocol.ext.allow=never", "-c", "protocol.file.allow=never", "clone", "--depth", "1", "--", url])
        .arg(dest)
        .status()
        .map_err(|e| format!("Failed to run git clone: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Git clone exited with status: {}", status))
    }
}

/// Core of [`install_theme_from_git`] with the clone step injectable for tests.
pub fn install_theme_with<F>(url: &str, target_name: &str, themes_dir: &Path, clone: F) -> Result<PathBuf, String>
where
    F: FnOnce(&str, &Path) -> Result<(), String>,
{
    if !validate_git_url(url) {
        return Err(format!("Invalid or insecure Git URL: '{}'", url));
    }

    if !validate_theme_name(target_name) {
        return Err(format!("Invalid theme name: '{}'", target_name));
    }

    fs::create_dir_all(themes_dir).map_err(|e| e.to_string())?;
    let target_path = themes_dir.join(target_name);
    let pid = std::process::id();
    let staging = themes_dir.join(format!(".{}.installing-{}", target_name, pid));
    let backup = themes_dir.join(format!(".{}.previous-{}", target_name, pid));

    let _ = fs::remove_dir_all(&staging);

    if let Err(e) = clone(url, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(e);
    }

    let _ = sanitize_installed_theme(&staging);

    if !staging.join("colors.toml").is_file() {
        let _ = fs::remove_dir_all(&staging);
        return Err("Repository is not a theme: colors.toml not found".to_string());
    }

    let had_previous = target_path.exists();
    if had_previous {
        let _ = fs::remove_dir_all(&backup);
        if let Err(e) = fs::rename(&target_path, &backup) {
            let _ = fs::remove_dir_all(&staging);
            return Err(format!("Failed to move existing theme aside: {}", e));
        }
    }

    if let Err(e) = fs::rename(&staging, &target_path) {
        if had_previous {
            let _ = fs::rename(&backup, &target_path);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(format!("Failed to install theme: {}", e));
    }

    if had_previous {
        let _ = fs::remove_dir_all(&backup);
    }

    Ok(target_path)
}

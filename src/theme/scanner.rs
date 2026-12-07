use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use crate::theme::colors::parse_colors_toml;
use crate::theme::model::{Theme, ThemeColors, Wallpaper};

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "gif"];

pub fn default_theme_search_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(home) = directories::BaseDirs::new() {
        let home_dir = home.home_dir();
        let user_themes = home_dir.join(".config/omarchy/themes");
        if user_themes.exists() {
            paths.push(user_themes);
        }
        let fedora_themes = home_dir.join(".config/omarchy-fedora/themes");
        if fedora_themes.exists() {
            paths.push(fedora_themes);
        }
    }
    let system_themes = PathBuf::from("/usr/share/omarchy/themes");
    if system_themes.exists() {
        paths.push(system_themes);
    }
    paths
}

pub fn detect_current_theme_name() -> Option<String> {
    let home = directories::BaseDirs::new()?;
    let state_file = home.home_dir().join(".local/state/omarchy/current/theme.name");
    if let Ok(content) = fs::read_to_string(state_file) {
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let link_path = home.home_dir().join(".local/state/omarchy/current/theme");
    if let Ok(target) = fs::read_link(link_path) {
        if let Some(name) = target.file_name().and_then(|n| n.to_str()) {
            return Some(name.to_string());
        }
    }
    None
}

pub fn detect_current_wallpaper_path() -> Option<PathBuf> {
    let home = directories::BaseDirs::new()?;
    let link_path = home.home_dir().join(".local/state/omarchy/current/background");
    if link_path.exists() {
        if let Ok(target) = fs::canonicalize(&link_path) {
            return Some(target);
        }
        return Some(link_path);
    }
    None
}

fn find_preview_image(theme_path: &Path) -> Option<PathBuf> {
    for ext in IMAGE_EXTENSIONS {
        let preview = theme_path.join(format!("preview.{}", ext));
        if preview.is_file() {
            return Some(preview);
        }
        let preview_caps = theme_path.join(format!("PREVIEW.{}", ext));
        if preview_caps.is_file() {
            return Some(preview_caps);
        }
    }

    // Fallback: first image in backgrounds/
    let backgrounds_dir = theme_path.join("backgrounds");
    if backgrounds_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(backgrounds_dir) {
            let mut images: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && p.extension()
                            .and_then(|ext| ext.to_str())
                            .map(|ext| IMAGE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
                            .unwrap_or(false)
                })
                .collect();
            images.sort();
            if let Some(first) = images.into_iter().next() {
                return Some(first);
            }
        }
    }

    None
}

pub fn scan_themes(search_paths: &[PathBuf], current_theme_name: Option<&str>) -> Vec<Theme> {
    let mut themes = Vec::new();
    let mut seen_names = HashSet::new();

    for base_path in search_paths {
        if !base_path.is_dir() {
            continue;
        }

        let entries = match fs::read_dir(base_path) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) if !n.starts_with('.') => n.to_string(),
                _ => continue,
            };

            if seen_names.contains(&name) {
                continue;
            }
            seen_names.insert(name.clone());

            let colors = path.join("colors.toml");
            let theme_colors = if colors.is_file() {
                fs::read_to_string(&colors)
                    .ok()
                    .and_then(|c| parse_colors_toml(&c).ok())
                    .unwrap_or_default()
            } else {
                ThemeColors::default()
            };

            let preview_path = find_preview_image(&path);
            let is_current = current_theme_name.map(|c| c == name).unwrap_or(false);

            themes.push(Theme {
                name,
                path,
                preview_path,
                colors: theme_colors,
                is_current,
            });
        }
    }

    themes.sort_by(|a, b| {
        b.is_current.cmp(&a.is_current)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    themes
}

pub fn scan_wallpapers(theme: &Theme, is_current_wallpaper: impl Fn(&Path) -> bool) -> Vec<Wallpaper> {
    let mut wallpapers = Vec::new();
    let bg_dir = theme.path.join("backgrounds");
    if !bg_dir.is_dir() {
        return wallpapers;
    }

    if let Ok(entries) = fs::read_dir(bg_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let is_image = path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| IMAGE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
                .unwrap_or(false);

            if is_image {
                let filename = path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                let is_current = is_current_wallpaper(&path);

                wallpapers.push(Wallpaper {
                    path,
                    filename,
                    theme_name: theme.name.clone(),
                    is_current,
                });
            }
        }
    }

    wallpapers.sort_by(|a, b| {
        b.is_current.cmp(&a.is_current)
            .then_with(|| a.filename.cmp(&b.filename))
    });

    wallpapers
}

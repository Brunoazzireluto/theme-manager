//! Central place for every filesystem location the app depends on.
//!
//! The "current theme" state directory follows Omarchy's layout
//! (`~/.local/state/omarchy/current/{theme,theme.name,background}`) so the
//! overlay behaves the same on Omarchy and on a Fedora setup whose
//! `theme-set` writes the same files. Override it with
//! `THEME_MANAGER_STATE_DIR`.

use std::path::PathBuf;

pub const STATE_DIR_ENV: &str = "THEME_MANAGER_STATE_DIR";

fn home_dir() -> PathBuf {
    directories::BaseDirs::new()
        .map(|b| b.home_dir().to_path_buf())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Resolve the state dir from an optional override value.
pub fn resolve_state_dir(override_value: Option<&str>) -> PathBuf {
    match override_value.map(str::trim) {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => home_dir().join(".local/state/omarchy/current"),
    }
}

/// Directory holding `theme` (symlink), `theme.name` and `background` (symlink).
pub fn state_dir() -> PathBuf {
    resolve_state_dir(std::env::var(STATE_DIR_ENV).ok().as_deref())
}

/// Resolve Noctalia's palettes dir from the relevant env values.
pub fn resolve_noctalia_palettes_dir(
    noctalia_config_home: Option<&str>,
    xdg_config_home: Option<&str>,
) -> PathBuf {
    let non_empty = |v: Option<&str>| v.map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from);
    let config = non_empty(noctalia_config_home)
        .or_else(|| non_empty(xdg_config_home).map(|x| x.join("noctalia")))
        .unwrap_or_else(|| home_dir().join(".config/noctalia"));
    config.join("palettes")
}

/// `~/.config/noctalia/palettes`, honouring `NOCTALIA_CONFIG_HOME` and `XDG_CONFIG_HOME`.
pub fn noctalia_palettes_dir() -> PathBuf {
    resolve_noctalia_palettes_dir(
        std::env::var("NOCTALIA_CONFIG_HOME").ok().as_deref(),
        std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
    )
}

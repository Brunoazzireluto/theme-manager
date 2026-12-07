# Omarchy Theme Manager Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a fast, keyboard-first, standalone Theme Manager & Overlay Picker in Rust (`egui`/`eframe`) for Omarchy and Fedora Hyprland environments.

**Architecture:** A standalone single-binary immediate-mode GUI application. It scans Omarchy theme directories, parses `colors.toml`, asynchronously manages thumbnail caches, displays a responsive visual overlay grid for themes and wallpapers, provides a sanitized Git installer, and dispatches theme changes via a tiered engine (Omarchy scripts -> Fedora scripts -> standalone hooks) before exiting cleanly.

**Tech Stack:** Rust 2021, `eframe` / `egui` 0.31, `toml`, `serde`, `serde_derive`, `image`, `walkdir`, `directories`, `sha2`, `regex`.

**Spec:** `docs/superpowers/specs/2026-12-07-omarchy-theme-manager-design.md`

## Global Constraints

- Standalone executable compiled with standard Cargo tooling on Linux (Wayland / X11).
- Compatible with Omarchy theme specifications: `colors.toml`, `backgrounds/`, `preview.png`.
- Adheres to one-shot picker dismissal: on theme/wallpaper selection via `Enter` or click, dispatches application in background and terminates immediately with exit code 0.
- Safe handling of corrupt image files and missing TOML keys without panic.
- Safety sanitization on Git-cloned themes preventing arbitrary code execution.

## Review Focus

1. **Missing or Corrupt `colors.toml`:** A theme directory exists but has no `colors.toml` or invalid syntax. Expected: falls back to safe default palette without crashing. (Covered in Task 1).
2. **Missing `preview.png`:** A theme has no `preview.png`. Expected: falls back to first valid image in `backgrounds/` or a generated color swatch card. (Covered in Task 2).
3. **Invalid Git URL / Malicious Repo Name:** A Git URL attempting directory traversal (e.g. `../../etc`) or invalid shell characters. Expected: rejected before execution. (Covered in Task 4).
4. **Huge Wallpaper File (4K/8K/Video):** Very large wallpaper image files in `backgrounds/`. Expected: scaled to thumbnail in background cache without blocking UI thread. (Covered in Task 5).
5. **Selection Signal on Shutdown:** Process exits on selection while background script (`omarchy-theme-set`) is spawned. Expected: child process is detached and survives parent exit. (Covered in Task 3).

---

### Task 1: Scaffolding, Domain Models & `colors.toml` Parser

**Files:**
- Create: `Cargo.toml`
- Create: `src/theme/mod.rs`
- Create: `src/theme/model.rs`
- Create: `src/theme/colors.rs`
- Test: `tests/colors_test.rs`

**Interfaces:**
- Produces:
  - `pub struct ThemeColors { pub background: (u8, u8, u8), pub foreground: (u8, u8, u8), pub primary: (u8, u8, u8), pub secondary: (u8, u8, u8), pub accents: Vec<(u8, u8, u8)> }`
  - `pub fn parse_colors_toml(content: &str) -> Result<ThemeColors, ColorsParseError>`
  - `pub struct Theme { pub name: String, pub path: PathBuf, pub preview_path: Option<PathBuf>, pub colors: ThemeColors, pub is_current: bool }`
  - `pub struct Wallpaper { pub path: PathBuf, pub filename: String, pub theme_name: String, pub is_current: bool }`

- [ ] **Step 1: Write failing integration test for `colors.toml` parsing**

In `tests/colors_test.rs`:
```rust
use omarchy_theme_manager::theme::colors::parse_colors_toml;

#[test]
fn test_parse_valid_colors_toml() {
    let toml_sample = r#"
        background = "#1e1e2e"
        foreground = "#cdd6f4"
        primary = "#89b4fa"
        secondary = "#f5c2e7"
        accent1 = "#f38ba8"
        accent2 = "#a6e3a1"
    "#;
    let colors = parse_colors_toml(toml_sample).expect("Should parse valid colors");
    assert_eq!(colors.background, (30, 30, 46));
    assert_eq!(colors.foreground, (205, 214, 244));
    assert_eq!(colors.primary, (137, 180, 250));
}

#[test]
fn test_parse_colors_toml_fallback_on_missing_fields() {
    let invalid_sample = "other = 123";
    let colors = parse_colors_toml(invalid_sample).expect("Should fallback gracefully");
    assert_eq!(colors.background, (24, 24, 37)); // Default dark fallback
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test colors_test`
Expected: FAIL (cargo project not yet configured or module not found).

- [ ] **Step 3: Setup Cargo.toml and implement `theme::model` and `theme::colors`**

Initialize `Cargo.toml` with dependencies:
- `serde = { version = "1.0", features = ["derive"] }`
- `toml = "0.8"`
- `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp"] }`
- `directories = "6.0"`
- `walkdir = "2.5"`
- `regex = "1.11"`
- `sha2 = "0.10"`

Implement hex-to-RGB parser with support for `#RRGGBB` and `#RGB` and default fallback colors.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test colors_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml src/ tests/
git commit -m "feat: setup project scaffolding and colors.toml parser"
```

---

### Task 2: Theme & Wallpaper Scanner

**Files:**
- Create: `src/theme/scanner.rs`
- Test: `tests/scanner_test.rs`

**Interfaces:**
- Consumes: `Theme`, `Wallpaper`, `ThemeColors`, `parse_colors_toml` from Task 1.
- Produces:
  - `pub fn scan_themes(search_paths: &[PathBuf], current_theme_name: Option<&str>) -> Vec<Theme>`
  - `pub fn scan_wallpapers(theme: &Theme, is_current_wallpaper: impl Fn(&Path) -> bool) -> Vec<Wallpaper>`
  - `pub fn detect_current_theme_name() -> Option<String>`
  - `pub fn detect_current_wallpaper_path() -> Option<PathBuf>`

- [ ] **Step 1: Write failing test for theme and wallpaper scanner**

In `tests/scanner_test.rs`:
```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test scanner_test`
Expected: FAIL (module not defined).

- [ ] **Step 3: Implement `theme::scanner`**

Scan directory paths in priority order:
1. `~/.config/omarchy/themes/`
2. `~/.config/omarchy-fedora/themes/`
3. `/usr/share/omarchy/themes/`
Read current theme from `~/.local/state/omarchy/current/theme.name` or symlink `~/.local/state/omarchy/current/theme`.
Detect wallpaper from `~/.local/state/omarchy/current/background`.
Look for `preview.png` or fallback to first file in `backgrounds/`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test scanner_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/theme/scanner.rs tests/scanner_test.rs
git commit -m "feat: implement theme and wallpaper directory scanner"
```

---

### Task 3: Tiered Theme & Wallpaper Applier

**Files:**
- Create: `src/theme/applier.rs`
- Test: `tests/applier_test.rs`

**Interfaces:**
- Consumes: `Theme`, `Wallpaper` from Task 1.
- Produces:
  - `pub enum ApplyTier { Omarchy, Fedora, StandaloneFallback }`
  - `pub fn detect_apply_tier() -> ApplyTier`
  - `pub fn apply_theme(theme_name: &str) -> std::io::Result<()>`
  - `pub fn apply_wallpaper(wallpaper_path: &Path) -> std::io::Result<()>`

- [ ] **Step 1: Write test for applier tier detection and command construction**

In `tests/applier_test.rs`:
```rust
use omarchy_theme_manager::theme::applier::{build_theme_command, ApplyTier};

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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test applier_test`
Expected: FAIL.

- [ ] **Step 3: Implement `theme::applier`**

Check PATH for `omarchy-theme-set` (Tier 1), then `theme-set` (Tier 2), otherwise StandaloneFallback (Tier 3).
In Tier 3, updates symlink `~/.local/state/omarchy/current/theme` and runs scripts in `~/.config/omarchy/hooks/theme-set.d/`.
For wallpapers, dispatches `omarchy-theme-bg-set`, `wallpaper-set`, or `swww img` / `hyprctl hyprpaper`.
Spawns child processes using detached process settings (`process::Command::new(...)`) so termination of the picker does not kill the applying script.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test applier_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/theme/applier.rs tests/applier_test.rs
git commit -m "feat: implement tiered theme and wallpaper applier"
```

---

### Task 4: Git Theme Installer & Security Sanitizer

**Files:**
- Create: `src/theme/installer.rs`
- Test: `tests/installer_test.rs`

**Interfaces:**
- Produces:
  - `pub fn extract_theme_name(url: &str) -> Option<String>`
  - `pub fn validate_theme_name(name: &str) -> bool`
  - `pub fn install_theme_from_git(url: &str, target_name: &str, target_dir: &Path) -> Result<PathBuf, InstallError>`
  - `pub fn sanitize_installed_theme(theme_path: &Path) -> Vec<String>` // Returns list of removed/ignored dangerous files

- [ ] **Step 1: Write tests for name extraction, validation and file sanitization**

In `tests/installer_test.rs`:
```rust
use omarchy_theme_manager::theme::installer::{extract_theme_name, validate_theme_name};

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
    assert!(validate_theme_name("tokyo-night_v2"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test installer_test`
Expected: FAIL.

- [ ] **Step 3: Implement `theme::installer`**

Sanitization logic:
- Validates regex `^[a-z0-9_][a-z0-9._+-]*$`.
- Clones repository using `std::process::Command::new("git").args(["clone", "--depth", "1", ...])`.
- Removes forbidden executable files (like arbitrary `.lua` or custom binaries) in accordance with Omarchy security guidelines.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test installer_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/theme/installer.rs tests/installer_test.rs
git commit -m "feat: implement git theme installer with name extraction and sanitization"
```

---

### Task 5: Thumbnail Disk Caching & Async Loader

**Files:**
- Create: `src/cache/mod.rs`
- Create: `src/cache/thumbnail.rs`
- Test: `tests/thumbnail_test.rs`

**Interfaces:**
- Produces:
  - `pub struct ThumbnailCache { pub cache_dir: PathBuf }`
  - `pub fn get_or_create_thumbnail(image_path: &Path, target_width: u32, target_height: u32) -> Result<PathBuf, CacheError>`
  - `pub fn load_image_to_color_image(image_path: &Path) -> Result<egui::ColorImage, ImageError>`

- [ ] **Step 1: Write test for thumbnail generation and cache keying**

In `tests/thumbnail_test.rs`:
```rust
use std::fs;
use tempfile::TempDir;
use image::{RgbImage, Rgb};
use omarchy_theme_manager::cache::thumbnail::get_or_create_thumbnail;

#[test]
fn test_thumbnail_caching() {
    let temp = TempDir::new().unwrap();
    let img_path = temp.path().join("test.png");
    let img = RgbImage::from_pixel(100, 100, Rgb([255, 0, 0]));
    img.save(&img_path).unwrap();

    let cache_dir = temp.path().join("cache");
    let thumb_path = get_or_create_thumbnail(&img_path, &cache_dir, 50, 50).unwrap();
    assert!(thumb_path.exists());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test thumbnail_test`
Expected: FAIL.

- [ ] **Step 3: Implement thumbnail generator with SHA256 keying and fast resizing**

Hashes `(canonical_path, file_size, mtime)` to create cache filename `<hash>.jpg`.
Resizes using `image::imageops::FilterType::Triangle` for rapid thumbnailing.
Saves to JPEG quality 80 in cache directory.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test thumbnail_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/cache/ tests/thumbnail_test.rs
git commit -m "feat: implement thumbnail disk caching and image loader"
```

---

### Task 6: Overlay UI & App Views (`egui`/`eframe`)

**Files:**
- Create: `src/ui/mod.rs`
- Create: `src/ui/components.rs`
- Create: `src/ui/themes_view.rs`
- Create: `src/ui/wallpapers_view.rs`
- Create: `src/ui/install_view.rs`
- Create: `src/app.rs`
- Test: `tests/ui_state_test.rs`

**Interfaces:**
- Produces:
  - `pub struct ThemeManagerApp { ... }`
  - `impl eframe::App for ThemeManagerApp`
  - `pub enum Tab { Themes, Wallpapers, Install }`

- [ ] **Step 1: Write unit test for UI state transitions and search filtering**

In `tests/ui_state_test.rs`:
```rust
use omarchy_theme_manager::app::{AppState, Tab};

#[test]
fn test_app_search_filter() {
    let mut state = AppState::default();
    state.search_query = "nord".to_string();
    assert_eq!(state.filter_matches("tokyo-night"), false);
    assert_eq!(state.filter_matches("nord-frost"), true);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test ui_state_test`
Expected: FAIL.

- [ ] **Step 3: Implement `app.rs` and UI components**

Implement:
- Translucent dark overlay window styling (`#181825` background, soft borders).
- Header with search bar, tab buttons (`[1] Temas`, `[2] Wallpapers`, `[3] Instalar`), and close button.
- Themes grid view with thumbnail image texture, theme title, and color swatch dots.
- Wallpapers grid view with thumbnail display.
- Install view with Git URL input, auto-derived name, and "Instalar" action button.
- Keyboard bindings: `Esc` closes window, `1`/`2`/`3` or `Tab` switches tabs, arrow keys navigate cards, `Enter` selects and applies (closes window immediately).

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test ui_state_test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/ui/ src/app.rs tests/ui_state_test.rs
git commit -m "feat: implement egui overlay UI and views"
```

---

### Task 7: Main Entrypoint, CLI Arguments & Verification

**Files:**
- Create: `src/main.rs`
- Create: `README.md`
- Create: `config/hyprland-rule.conf`

**Interfaces:**
- Produces:
  - Standalone binary `omarchy-theme-manager`
  - Support for CLI flags: `--themes`, `--wallpapers`, `--install <url>`

- [ ] **Step 1: Implement `src/main.rs` configuring `eframe::NativeOptions`**

Configure `eframe::NativeOptions`:
- `viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]).with_decorations(false).with_transparent(true).with_resizable(false)`
- Parses CLI arguments to select initial tab (`--themes`, `--wallpapers`, `--install <url>`).

- [ ] **Step 2: Verify full build and test suite**

Run: `cargo test`
Expected: All unit & integration tests PASS.

- [ ] **Step 3: Provide Hyprland overlay rule in `config/hyprland-rule.conf`**

```conf
# Floating centered overlay rule for omarchy-theme-manager
windowrulev2 = float, class:^(omarchy-theme-manager)$
windowrulev2 = center, class:^(omarchy-theme-manager)$
windowrulev2 = size 960 640, class:^(omarchy-theme-manager)$
windowrulev2 = pin, class:^(omarchy-theme-manager)$
windowrulev2 = stayfocused, class:^(omarchy-theme-manager)$
```

- [ ] **Step 4: Run the built application on Omarchy system for smoke testing**

Run: `cargo run -- --themes`
Expected: Window opens smoothly, displays Omarchy themes with thumbnails and color swatches, responds to keyboard navigation, and exits on selection or `Esc`.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs README.md config/
git commit -m "feat: complete main entrypoint, Hyprland rules and documentation"
```

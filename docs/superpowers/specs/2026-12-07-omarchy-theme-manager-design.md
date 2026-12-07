# Design Document: Omarchy Theme Manager (Rust)

**Date:** 2026-12-07  
**Author:** AI Assistant & Bruno Oliveira  
**Status:** In Review  
**Project Path:** `/home/bruno_oliveira/Projects/omarchy-theme-manager`

---

## 1. Intent & Context

The goal is to create a fast, native, standalone **Theme Manager & Visual Overlay Picker** written in **Rust**.
It will manage desktop themes adhering to the Omarchy specification (`colors.toml`, `backgrounds/`, and `preview.png`), enabling seamless use on the current **Omarchy (Arch Linux + Hyprland)** desktop and on a custom **Fedora** system (with Hyprland and Quickshell).

Currently, Omarchy delegates theme and wallpaper picking to bash scripts and Quickshell IPC. This Rust tool provides an independent, keyboard-first, and highly responsive GUI overlay that previews themes and wallpapers, installs themes from Git repositories, and applies them to the desktop environment.

---

## 2. Goals, Non-Goals & Anti-Goals

### Goals
1. **Visual Theme Browser & Picker:**
   - Scan theme directories: `~/.config/omarchy/themes/`, `/usr/share/omarchy/themes/`, and configurable fallback paths (`~/.config/omarchy-fedora/themes/`).
   - Display a responsive grid of theme cards with thumbnail preview (`preview.png`), theme name, and color swatch preview extracted from `colors.toml`.
   - Real-time search filter by theme name.
   - Keyboard navigation (arrows, Enter, Esc) and mouse click support.
   - **One-Shot Picker Lifecycle:** Pressing `Enter` or clicking applies the selected theme and immediately dismisses the overlay.
2. **Visual Wallpaper Browser & Picker:**
   - Scan and display wallpapers for the current theme by default, with a toggle to browse across all themes.
   - Fast asynchronous thumbnail generation and caching to avoid UI stutter.
   - Select and set wallpaper with instant application and exit.
3. **Theme Installer (Git):**
   - User input for Git repository URL (e.g. `https://github.com/...` or SSH URL).
   - Auto-derivation of theme name from repository URL with ability to customize before clone.
   - Validation and sanitation of theme contents (preventing arbitrary script execution).
   - Background cloning into the user themes directory (`~/.config/omarchy/themes/<name>`).
   - Progress / status feedback in the UI without freezing.
4. **Theme Application Engine:**
   - Parse `colors.toml` (standard Omarchy format: background, foreground, accent, ansi colors, etc.).
   - Support tiered execution strategy:
     - **Tier 1 (Omarchy):** If `omarchy-theme-set` / `omarchy-theme-bg-set` exists in PATH, dispatch directly.
     - **Tier 2 (Fedora Custom):** If `theme-set` / `wallpaper-set` exists in PATH, dispatch to custom user scripts.
     - **Tier 3 (Standalone Fallback):** Update state symlinks (`~/.local/state/omarchy/current/theme`), apply wallpaper via `swww` / `hyprpaper`, and execute scripts in `~/.config/omarchy/hooks/theme-set.d/` or `~/.config/omarchy-fedora/hooks/theme-set.d/`.

### Non-Goals
- Replacing the entire Omarchy shell, status bar, or dock (handled by Quickshell/Waybar).
- System-level package installation (`dnf`, `pacman`).
- Custom color palette editor (manual editing of `colors.toml` remains user-controlled).

### Anti-Goals
- No blocking the UI thread during image loading, disk I/O, or Git network cloning.
- No heavy web-based runtime (Electron/Tauri) or high memory footprint.
- No crash or panic on missing or corrupt image/TOML files.

---

## 3. Approaches Considered

1. **Approach 1: Rust GUI with `egui` / `eframe` (Selected)**
   - *Architecture:* Immediate-mode Rust GUI compiled to a single binary. Rendered via OpenGL/WGPU with translucent floating window.
   - *Hyprland Integration:* Configured with floating window rule (`windowrulev2 = float, class:^(omarchy-theme-manager)$`, `center`, `pin`).
   - *Trade-offs:* Extremely fast startup (<50ms), low memory consumption (~30-50MB), cross-distro portability without distro-specific widget dependencies. Requires a simple Hyprland window rule for popup behavior.

2. **Approach 2: Rust with `iced` + `wlr-layer-shell`**
   - *Architecture:* Uses Wayland layer-shell protocol to appear on `Layer::Overlay`.
   - *Trade-offs:* True Wayland overlay without window rules, but restricts testing to compositors supporting `wlr-layer-shell` and has higher build complexity and API volatility.

3. **Approach 3: Rust CLI Core + Quickshell QML Frontend**
   - *Architecture:* Rust binary acts only as daemon/CLI backend; GUI rendered by Quickshell.
   - *Trade-offs:* Blends 100% with Omarchy shell widgets, but couples the tool strictly to Quickshell being installed and working, failing the requirement of an independent tool runnable on varied setups.

---

## 4. UI/UX Design & Interactions

### Layout & Look
- **Window Dimensions:** Default ~920x640, centered, no OS titlebar decoration (custom sleek header).
- **Dark Modern Theme:** Adapts to current desktop palette or clean dark translucent backdrop (`#181825` with soft rounded corners and borders).
- **Header Bar:**
  - Search bar input with immediate auto-focus.
  - Tab Switcher: `[1] Temas (Themes)` | `[2] Wallpapers` | `[3] Instalar (Install)`.
  - Close button (`✕`) and status spinner/indicator.
- **Main View Area:**
  - **Themes Tab:** Scrollable grid of theme cards. Each card displays:
    - Cover image thumbnail (aspect ratio preserved, rounded corners).
    - Theme title.
    - 5-color accent dots/palette extracted from `colors.toml`.
    - "Atual" (Active) badge on the currently selected theme.
  - **Wallpapers Tab:** Scrollable grid of wallpapers available in the active theme's `backgrounds/` folder.
    - High-resolution thumbnails cached on disk.
    - Click or Enter to apply instantly.
  - **Install Tab:**
    - Text box for Git repository URL.
    - "Instalar Tema" button.
    - Live output/status log showing cloning and validation results.

### Keybindings
- `Esc`: Close window immediately.
- `Tab` / `Shift+Tab` or `Alt+1`, `Alt+2`, `Alt+3`: Switch between views.
- `/`: Focus search input.
- `Arrow Keys`: Move focus in the card grid.
- `Enter`: Apply selected theme or wallpaper.

---

## 5. Architecture & Data Structures

### Crates & Dependencies
- `eframe` / `egui`: Fast immediate-mode GUI.
- `image`: Image decoding, thumbnail resizing.
- `tokio`: Async runtime for background operations (Git clone, background file scanning).
- `serde`, `toml`: Parsing `colors.toml` and configuration files.
- `directories`: XDG base directory resolution (`~/.config`, `~/.cache`, `~/.local/state`).
- `walkdir`: Fast recursive directory scanning.
- `git2` or `std::process::Command` with `git`: Git repository cloning and verification.

### Core Data Models
```rust
pub struct Theme {
    pub name: String,
    pub path: PathBuf,
    pub preview_path: Option<PathBuf>,
    pub colors: ThemeColors,
    pub is_current: bool,
}

pub struct ThemeColors {
    pub background: egui::Color32,
    pub foreground: egui::Color32,
    pub primary: egui::Color32,
    pub secondary: egui::Color32,
    pub accents: Vec<egui::Color32>,
}

pub struct Wallpaper {
    pub path: PathBuf,
    pub filename: String,
    pub theme_name: String,
    pub is_current: bool,
}
```

### Thumbnail Cache Strategy
- Thumbnails stored under `~/.cache/omarchy-theme-manager/thumbnails/<hash>.jpg`.
- Stored at 400x225 (16:9) max resolution for rapid rendering.
- Loaded into texture memory asynchronously to guarantee 60 FPS scrolling.

---

## 6. Compatibility & Desktop Environment Integration

1. **Omarchy Compatibility:**
   - Detects `omarchy-theme-set` in PATH.
   - If present, applying a theme triggers `omarchy-theme-set <name>`.
   - Applying a wallpaper triggers `omarchy-theme-bg-set <path>`.
2. **Standalone / Fedora Compatibility:**
   - If `omarchy-theme-set` is not present:
     - Writes current theme symlink to `~/.local/state/omarchy/current/theme` (and `~/.config/omarchy-fedora/current/theme`).
     - Sets wallpaper via `swww img <path>` or `hyprctl hyprpaper wallpaper ",<path>"` if available.
     - Executes hook scripts in `~/.config/omarchy/hooks/theme-set.d/` or `~/.config/omarchy-fedora/hooks/theme-set.d/`.

---

## 7. Directory & Project Structure
```text
/home/bruno_oliveira/Projects/omarchy-theme-manager/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── app.rs               # egui App state, tabs, event loop
│   ├── theme/
│   │   ├── mod.rs
│   │   ├── model.rs         # Theme, Colors, Wallpaper models
│   │   ├── scanner.rs       # Scanning theme & wallpaper directories
│   │   ├── colors.rs        # TOML parsing & color conversion
│   │   ├── installer.rs     # Git clone & validation
│   │   └── applier.rs       # Desktop switching logic (Omarchy & Fedora)
│   ├── cache/
│   │   ├── mod.rs
│   │   └── thumbnail.rs     # Async image resize & disk caching
│   └── ui/
│       ├── mod.rs
│       ├── components.rs    # Search bar, card components, color dots
│       ├── themes_view.rs   # Themes grid view
│       ├── wallpapers_view.rs # Wallpapers grid view
│       └── install_view.rs  # Git install view
└── docs/
    └── superpowers/specs/2026-12-07-omarchy-theme-manager-design.md
```

---

## 8. Builder Freedom & Discretion
The builder is free to:
- Choose the exact internal channel/task abstraction (e.g. `crossbeam-channel` or `tokio::sync::mpsc`).
- Tune thumbnail sizes and grid padding for optimal visual balance.
- Enhance CLI arguments (e.g. `--themes-only`, `--wallpapers-only`, `--install <url>`) for scripting integration.

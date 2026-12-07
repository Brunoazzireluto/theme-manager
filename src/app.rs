use std::collections::HashMap;
use std::path::PathBuf;
use egui::{Color32, Frame, Margin, Vec2};
use crate::cache::thumbnail::{default_cache_dir, AsyncThumbnailLoader, ThumbnailStatus};
use crate::theme::applier::{apply_theme, apply_wallpaper, notify_error};
use crate::theme::model::{Theme, Wallpaper};
use crate::theme::palette::SystemPalette;
use crate::theme::scanner::{
    default_theme_search_paths, detect_current_theme_name, detect_current_wallpaper_path,
    scan_themes, scan_wallpapers,
};
use crate::ui::install_view::{render_install_view, InstallState};
use crate::ui::themes_view::{render_themes_grid, TextureSlot};
use crate::ui::wallpapers_view::render_wallpapers_grid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Themes,
    Wallpapers,
    Install,
}

#[derive(Debug)]
pub struct AppState {
    pub current_tab: Tab,
    pub search_query: String,
    pub selected_theme_idx: usize,
    pub selected_wallpaper_idx: usize,
    pub all_wallpapers_mode: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_tab: Tab::Themes,
            search_query: String::new(),
            selected_theme_idx: 0,
            selected_wallpaper_idx: 0,
            all_wallpapers_mode: false,
        }
    }
}

impl AppState {
    pub fn filter_matches(&self, name: &str) -> bool {
        if self.search_query.trim().is_empty() {
            true
        } else {
            name.to_lowercase().contains(&self.search_query.trim().to_lowercase())
        }
    }

    pub fn switch_tab(&mut self, tab: Tab) {
        self.current_tab = tab;
        self.search_query.clear();
        self.selected_theme_idx = 0;
        self.selected_wallpaper_idx = 0;
    }
}

pub struct ThemeManagerApp {
    pub state: AppState,
    pub themes: Vec<Theme>,
    pub wallpapers: Vec<Wallpaper>,
    pub textures: HashMap<PathBuf, TextureSlot>,
    pub loader: AsyncThumbnailLoader,
    pub install_state: InstallState,
    pub palette: SystemPalette,
}

impl ThemeManagerApp {
    pub fn new(initial_tab: Tab) -> Self {
        let cache_dir = default_cache_dir();
        let loader = AsyncThumbnailLoader::new(cache_dir);
        let palette = SystemPalette::load_current();

        let mut app = Self {
            state: AppState {
                current_tab: initial_tab,
                ..Default::default()
            },
            themes: Vec::new(),
            wallpapers: Vec::new(),
            textures: HashMap::new(),
            loader,
            install_state: InstallState::default(),
            palette,
        };
        app.reload_data();
        app
    }

    pub fn reload_data(&mut self) {
        let current_theme = detect_current_theme_name();
        let current_wp = detect_current_wallpaper_path();
        let search_paths = default_theme_search_paths();

        self.themes = scan_themes(&search_paths, current_theme.as_deref());

        self.reload_wallpapers(current_wp.as_deref());
    }

    pub fn reload_wallpapers(&mut self, current_wp: Option<&std::path::Path>) {
        self.wallpapers.clear();
        let current_theme_name = detect_current_theme_name();

        let is_curr = |p: &std::path::Path| {
            if let Some(c) = current_wp {
                c == p || (c.file_name().is_some() && c.file_name() == p.file_name())
            } else {
                false
            }
        };

        if self.state.all_wallpapers_mode {
            for theme in &self.themes {
                let wps = scan_wallpapers(theme, is_curr);
                self.wallpapers.extend(wps);
            }
        } else {
            let active_theme = self.themes.iter().find(|t| {
                current_theme_name.as_deref().map(|c| c == t.name).unwrap_or(false)
            }).or_else(|| self.themes.first());

            if let Some(theme) = active_theme {
                self.wallpapers = scan_wallpapers(theme, is_curr);
            }
        }
    }

    fn apply_and_exit_theme(&self, ctx: &egui::Context, theme_name: &str) {
        if let Err(e) = apply_theme(theme_name) {
            notify_error(&format!("Não foi possível aplicar o tema '{}': {}", theme_name, e));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn apply_and_exit_wallpaper(&self, ctx: &egui::Context, wallpaper_path: &std::path::Path) {
        if let Err(e) = apply_wallpaper(wallpaper_path) {
            notify_error(&format!("Não foi possível aplicar o wallpaper '{}': {}", wallpaper_path.display(), e));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for ThemeManagerApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx_owned = root_ui.ctx().clone();
        let ctx = &ctx_owned;
        // Drain newly completed thumbnails from background worker
        for (path, status) in self.loader.drain_results() {
            match status {
                ThumbnailStatus::Success(color_img) => {
                    let handle = ctx.load_texture(
                        path.to_string_lossy(),
                        color_img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.textures.insert(path, TextureSlot::Loaded(handle));
                    ctx.request_repaint();
                }
                ThumbnailStatus::Failed(_) => {
                    self.textures.insert(path, TextureSlot::Failed);
                }
            }
        }

        // Global keyboard shortcuts.
        let (escape, tab_next, num1, num2, num3) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Tab),
                i.key_pressed(egui::Key::Num1),
                i.key_pressed(egui::Key::Num2),
                i.key_pressed(egui::Key::Num3),
            )
        });

        if escape {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Tab switches mode cyclically: Themes -> Wallpapers -> Install -> Themes
        if tab_next {
            match self.state.current_tab {
                Tab::Themes => self.state.switch_tab(Tab::Wallpapers),
                Tab::Wallpapers => self.state.switch_tab(Tab::Install),
                Tab::Install => self.state.switch_tab(Tab::Themes),
            }
        }

        // Number keys (when not actively typing in an input field)
        if !ctx.egui_wants_keyboard_input() {
            if num1 {
                self.state.switch_tab(Tab::Themes);
            }
            if num2 {
                self.state.switch_tab(Tab::Wallpapers);
            }
            if num3 {
                self.state.switch_tab(Tab::Install);
            }
        }

        // Visual styles mirroring system theme palette + transparency
        let mut visuals = egui::Visuals::dark();
        let bg = Color32::from_rgba_premultiplied(
            self.palette.background.0,
            self.palette.background.1,
            self.palette.background.2,
            225,
        );
        visuals.panel_fill = bg;
        visuals.window_fill = bg;
        visuals.window_corner_radius = egui::CornerRadius::same(12);
        visuals.override_text_color = Some(Color32::from_rgb(
            self.palette.foreground.0,
            self.palette.foreground.1,
            self.palette.foreground.2,
        ));
        ctx.set_visuals(visuals);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(bg).inner_margin(Margin::same(16)))
            .show(root_ui, |ui| {
                // Header Bar: Mode indicator + Search / Checkbox (NO BUTTONS)
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);

                    // Discrete mode label
                    let mode_label = match self.state.current_tab {
                        Tab::Themes => "Temas",
                        Tab::Wallpapers => "Wallpapers",
                        Tab::Install => "Instalar",
                    };
                    ui.colored_label(
                        Color32::from_rgb(self.palette.accent.0, self.palette.accent.1, self.palette.accent.2),
                        format!("● {}", mode_label),
                    );

                    ui.colored_label(
                        Color32::from_rgb(self.palette.muted.0, self.palette.muted.1, self.palette.muted.2),
                        "(Tab alterna)",
                    );

                    if self.state.current_tab != Tab::Install {
                        let search_edit = ui.add(
                            egui::TextEdit::singleline(&mut self.state.search_query)
                                .hint_text("🔍 Buscar...")
                                .desired_width(280.0),
                        );
                        if search_edit.changed() {
                            self.state.selected_theme_idx = 0;
                            self.state.selected_wallpaper_idx = 0;
                        }

                        // Wallpapers mode toggle
                        if self.state.current_tab == Tab::Wallpapers {
                            if ui.checkbox(&mut self.state.all_wallpapers_mode, "Todos os temas").changed() {
                                let current_wp = detect_current_wallpaper_path();
                                self.reload_wallpapers(current_wp.as_deref());
                            }
                        }
                    }
                });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(12.0);

                // Body content based on active tab
                match self.state.current_tab {
                    Tab::Themes => {
                        let filtered_names: Vec<(String, usize)> = self.themes
                            .iter()
                            .enumerate()
                            .filter(|(_, t)| self.state.filter_matches(&t.name))
                            .map(|(i, t)| (t.name.clone(), i))
                            .collect();

                        if filtered_names.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.colored_label(
                                    Color32::from_rgb(self.palette.muted.0, self.palette.muted.1, self.palette.muted.2),
                                    "Nenhum tema encontrado.",
                                );
                            });
                        } else {
                            let count = filtered_names.len();
                            let right = ctx.input(|i| i.key_pressed(egui::Key::ArrowRight));
                            let left = ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft));
                            let up = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp));
                            let down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
                            let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
                            let cols = 4;

                            if right && self.state.selected_theme_idx + 1 < count {
                                self.state.selected_theme_idx += 1;
                            }
                            if left && self.state.selected_theme_idx > 0 {
                                self.state.selected_theme_idx -= 1;
                            }
                            if down && self.state.selected_theme_idx + cols < count {
                                self.state.selected_theme_idx += cols;
                            }
                            if up && self.state.selected_theme_idx >= cols {
                                self.state.selected_theme_idx -= cols;
                            }
                            if enter {
                                if let Some((name, _)) = filtered_names.get(self.state.selected_theme_idx) {
                                    self.apply_and_exit_theme(ctx, name);
                                }
                            }

                            let display_themes: Vec<Theme> = filtered_names
                                .iter()
                                .map(|(_, idx)| self.themes[*idx].clone())
                                .collect();

                            if let Some(clicked) = render_themes_grid(
                                ui,
                                &display_themes,
                                self.state.selected_theme_idx,
                                &mut self.textures,
                                &self.loader,
                                &self.palette,
                            ) {
                                if let Some(theme) = display_themes.get(clicked) {
                                    self.apply_and_exit_theme(ctx, &theme.name);
                                }
                            }
                        }
                    }
                    Tab::Wallpapers => {
                        let filtered_wps: Vec<(PathBuf, usize)> = self.wallpapers
                            .iter()
                            .enumerate()
                            .filter(|(_, w)| self.state.filter_matches(&w.filename) || self.state.filter_matches(&w.theme_name))
                            .map(|(i, w)| (w.path.clone(), i))
                            .collect();

                        if filtered_wps.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.colored_label(
                                    Color32::from_rgb(self.palette.muted.0, self.palette.muted.1, self.palette.muted.2),
                                    "Nenhum wallpaper encontrado.",
                                );
                            });
                        } else {
                            let count = filtered_wps.len();
                            let right = ctx.input(|i| i.key_pressed(egui::Key::ArrowRight));
                            let left = ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft));
                            let up = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp));
                            let down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
                            let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
                            let cols = 4;

                            if right && self.state.selected_wallpaper_idx + 1 < count {
                                self.state.selected_wallpaper_idx += 1;
                            }
                            if left && self.state.selected_wallpaper_idx > 0 {
                                self.state.selected_wallpaper_idx -= 1;
                            }
                            if down && self.state.selected_wallpaper_idx + cols < count {
                                self.state.selected_wallpaper_idx += cols;
                            }
                            if up && self.state.selected_wallpaper_idx >= cols {
                                self.state.selected_wallpaper_idx -= cols;
                            }
                            if enter {
                                if let Some((path, _)) = filtered_wps.get(self.state.selected_wallpaper_idx) {
                                    self.apply_and_exit_wallpaper(ctx, path);
                                }
                            }

                            let display_wps: Vec<Wallpaper> = filtered_wps
                                .iter()
                                .map(|(_, idx)| self.wallpapers[*idx].clone())
                                .collect();

                            if let Some(clicked) = render_wallpapers_grid(
                                ui,
                                &display_wps,
                                self.state.selected_wallpaper_idx,
                                &mut self.textures,
                                &self.loader,
                                &self.palette,
                            ) {
                                if let Some(wp) = display_wps.get(clicked) {
                                    self.apply_and_exit_wallpaper(ctx, &wp.path);
                                }
                            }
                        }
                    }
                    Tab::Install => {
                        if let Some(_installed_name) = render_install_view(ui, &mut self.install_state, &self.palette) {
                            self.reload_data();
                        }
                    }
                }
            });
    }
}

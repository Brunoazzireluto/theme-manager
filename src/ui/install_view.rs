use std::sync::mpsc::{channel, Receiver};
use std::thread;
use egui::{Color32, CornerRadius, Frame, Stroke, Ui};
use crate::theme::installer::{default_user_themes_dir, extract_theme_name, install_theme_from_git, validate_git_url, validate_theme_name};
use crate::theme::palette::SystemPalette;

pub struct InstallState {
    pub git_url: String,
    pub custom_name: String,
    pub status_message: Option<(String, bool)>, // (message, is_success)
    pub is_installing: bool,
    pub rx: Option<Receiver<Result<String, String>>>,
}

impl Default for InstallState {
    fn default() -> Self {
        Self {
            git_url: String::new(),
            custom_name: String::new(),
            status_message: None,
            is_installing: false,
            rx: None,
        }
    }
}

pub fn render_install_view(ui: &mut Ui, state: &mut InstallState, palette: &SystemPalette) -> Option<String> {
    let mut installed_theme = None;

    // Check if background install finished
    if let Some(ref rx) = state.rx {
        if let Ok(result) = rx.try_recv() {
            state.is_installing = false;
            match result {
                Ok(name) => {
                    state.status_message = Some((
                        format!("Tema '{}' instalado com sucesso!", name),
                        true,
                    ));
                    installed_theme = Some(name);
                    state.git_url.clear();
                    state.custom_name.clear();
                }
                Err(err) => {
                    state.status_message = Some((format!("Erro: {}", err), false));
                }
            }
            state.rx = None;
        }
    }

    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        ui.heading("Instalar Novo Tema via Git");
        ui.label("Digite a URL do repositório Git do tema compatível com Omarchy.");
        ui.add_space(20.0);

        Frame::new()
            .fill(Color32::from_rgba_premultiplied(
                palette.lighter_background.0,
                palette.lighter_background.1,
                palette.lighter_background.2,
                200,
            ))
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(palette.selection.0, palette.selection.1, palette.selection.2)))
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_max_width(550.0);
                ui.vertical(|ui| {
                    ui.label("URL do Repositório Git:");
                    let url_input = ui.add_enabled(
                        !state.is_installing,
                        egui::TextEdit::singleline(&mut state.git_url)
                            .hint_text("https://github.com/usuario/meu-tema.git")
                            .desired_width(f32::INFINITY),
                    );

                    if url_input.changed() {
                        if let Some(derived) = extract_theme_name(&state.git_url) {
                            state.custom_name = derived;
                        }
                    }

                    ui.add_space(10.0);
                    ui.label("Nome da Pasta do Tema:");
                    ui.add_enabled(
                        !state.is_installing,
                        egui::TextEdit::singleline(&mut state.custom_name)
                            .hint_text("nome-do-tema")
                            .desired_width(f32::INFINITY),
                    );

                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        let can_install = !state.git_url.trim().is_empty()
                            && validate_git_url(&state.git_url)
                            && validate_theme_name(&state.custom_name)
                            && !state.is_installing;

                        if ui.add_enabled(can_install, egui::Button::new("  Clonar e Instalar  ")).clicked() {
                            state.is_installing = true;
                            state.status_message = Some(("Clonando repositório Git em segundo plano...".to_string(), true));
                            let url = state.git_url.clone();
                            let name = state.custom_name.clone();
                            let themes_dir = default_user_themes_dir();

                            let (tx, rx) = channel();
                            thread::spawn(move || {
                                let res = install_theme_from_git(&url, &name, &themes_dir)
                                    .map(|_| name);
                                let _ = tx.send(res);
                            });
                            state.rx = Some(rx);
                        }

                        if state.is_installing {
                            ui.spinner();
                            ui.label("Instalando...");
                        }
                    });

                    if let Some((msg, is_success)) = &state.status_message {
                        ui.add_space(15.0);
                        let color = if *is_success {
                            Color32::from_rgb(palette.accent.0, palette.accent.1, palette.accent.2)
                        } else {
                            Color32::from_rgb(palette.red.0, palette.red.1, palette.red.2)
                        };
                        ui.colored_label(color, msg);
                    }
                });
            });
    });

    installed_theme
}

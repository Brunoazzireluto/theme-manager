use egui::{Color32, CornerRadius, Frame, Stroke, Ui};
use crate::theme::installer::{default_user_themes_dir, extract_theme_name, install_theme_from_git, validate_theme_name};

#[derive(Debug, Default)]
pub struct InstallState {
    pub git_url: String,
    pub custom_name: String,
    pub status_message: Option<(String, bool)>, // (message, is_success)
    pub is_installing: bool,
}

pub fn render_install_view(ui: &mut Ui, state: &mut InstallState) -> Option<String> {
    let mut installed_theme = None;

    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        ui.heading("Instalar Novo Tema via Git");
        ui.label("Digite a URL do repositório Git do tema compatível com Omarchy.");
        ui.add_space(20.0);

        Frame::new()
            .fill(Color32::from_rgb(26, 27, 38))
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 47, 60)))
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_max_width(550.0);
                ui.vertical(|ui| {
                    ui.label("URL do Repositório Git:");
                    let url_input = ui.add(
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
                    ui.add(
                        egui::TextEdit::singleline(&mut state.custom_name)
                            .hint_text("nome-do-tema")
                            .desired_width(f32::INFINITY),
                    );

                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        let can_install = !state.git_url.trim().is_empty()
                            && validate_theme_name(&state.custom_name)
                            && !state.is_installing;

                        if ui.add_enabled(can_install, egui::Button::new("  Clonar e Instalar  ")).clicked() {
                            let themes_dir = default_user_themes_dir();
                            match install_theme_from_git(&state.git_url, &state.custom_name, &themes_dir) {
                                Ok(_) => {
                                    state.status_message = Some((
                                        format!("Tema '{}' instalado com sucesso!", state.custom_name),
                                        true,
                                    ));
                                    installed_theme = Some(state.custom_name.clone());
                                    state.git_url.clear();
                                    state.custom_name.clear();
                                }
                                Err(err) => {
                                    state.status_message = Some((format!("Erro: {}", err), false));
                                }
                            }
                        }
                    });

                    if let Some((msg, is_success)) = &state.status_message {
                        ui.add_space(15.0);
                        let color = if *is_success {
                            Color32::from_rgb(166, 227, 161)
                        } else {
                            Color32::from_rgb(243, 139, 168)
                        };
                        ui.colored_label(color, msg);
                    }
                });
            });
    });

    installed_theme
}

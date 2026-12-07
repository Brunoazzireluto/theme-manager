use std::collections::HashMap;
use std::path::{Path, PathBuf};
use egui::{Color32, CornerRadius, Frame, Response, Stroke, TextureHandle, Ui, Vec2};
use crate::cache::thumbnail::{default_cache_dir, get_or_create_thumbnail, load_image_to_color_image};
use crate::theme::model::Theme;
use crate::ui::components::theme_color_swatches;

pub fn render_themes_grid(
    ui: &mut Ui,
    themes: &[Theme],
    selected_index: usize,
    textures: &mut HashMap<PathBuf, TextureHandle>,
) -> Option<usize> {
    let mut clicked_index = None;
    let card_width = 190.0;
    let card_height = 145.0;

    let available_width = ui.available_width();
    let cols = ((available_width / (card_width + 12.0)).floor() as usize).max(1);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("themes_grid")
                .spacing(Vec2::new(12.0, 12.0))
                .show(ui, |ui| {
                    for (i, theme) in themes.iter().enumerate() {
                        let is_focused = i == selected_index;
                        if render_theme_card(ui, theme, is_focused, card_width, card_height, textures).clicked() {
                            clicked_index = Some(i);
                        }

                        if (i + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
        });

    clicked_index
}

fn render_theme_card(
    ui: &mut Ui,
    theme: &Theme,
    is_focused: bool,
    width: f32,
    height: f32,
    textures: &mut HashMap<PathBuf, TextureHandle>,
) -> Response {
    let bg_color = if is_focused {
        Color32::from_rgb(40, 42, 54)
    } else {
        Color32::from_rgb(26, 27, 38)
    };

    let border_stroke = if is_focused {
        Stroke::new(2.0_f32, Color32::from_rgb(137, 180, 250))
    } else if theme.is_current {
        Stroke::new(1.5_f32, Color32::from_rgb(166, 227, 161))
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(45, 47, 60))
    };

    Frame::new()
        .fill(bg_color)
        .corner_radius(CornerRadius::same(8))
        .stroke(border_stroke)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_height(height);

            ui.vertical(|ui| {
                // Thumbnail preview area
                let img_height = 80.0;
                let img_rect = ui.allocate_space(Vec2::new(width, img_height)).1;

                if let Some(preview_path) = &theme.preview_path {
                    if let Some(texture) = get_texture(ui.ctx(), textures, preview_path) {
                        ui.painter().image(
                            texture.id(),
                            img_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        ui.painter().rect_filled(
                            img_rect,
                            CornerRadius::same(4),
                            Color32::from_rgb(theme.colors.background.0, theme.colors.background.1, theme.colors.background.2),
                        );
                    }
                } else {
                    ui.painter().rect_filled(
                        img_rect,
                        CornerRadius::same(4),
                        Color32::from_rgb(theme.colors.background.0, theme.colors.background.1, theme.colors.background.2),
                    );
                }

                ui.add_space(6.0);

                // Title & Current badge
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(205, 214, 244), &theme.name);
                    if theme.is_current {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.colored_label(Color32::from_rgb(166, 227, 161), "✔ Atual");
                        });
                    }
                });

                ui.add_space(2.0);

                // Color swatches
                theme_color_swatches(ui, &theme.colors);
            });
        })
        .response
        .interact(egui::Sense::click())
}

pub fn get_texture<'a>(
    ctx: &egui::Context,
    textures: &'a mut HashMap<PathBuf, TextureHandle>,
    path: &Path,
) -> Option<&'a TextureHandle> {
    if !textures.contains_key(path) {
        let cache_dir = default_cache_dir();
        let thumb_path = get_or_create_thumbnail(path, &cache_dir, 380, 214).ok()?;
        let color_img = load_image_to_color_image(&thumb_path).ok()?;
        let handle = ctx.load_texture(
            path.to_string_lossy(),
            color_img,
            egui::TextureOptions::LINEAR,
        );
        textures.insert(path.to_path_buf(), handle);
    }
    textures.get(path)
}

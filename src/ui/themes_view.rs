use std::collections::HashMap;
use std::path::{Path, PathBuf};
use egui::{Color32, CornerRadius, Frame, Response, Stroke, TextureHandle, Ui, Vec2};
use crate::cache::thumbnail::AsyncThumbnailLoader;
use crate::theme::model::Theme;
use crate::theme::palette::SystemPalette;
use crate::ui::components::theme_color_swatches;

#[derive(Clone)]
pub enum TextureSlot {
    Loading,
    Loaded(TextureHandle),
    Failed,
}

pub fn render_themes_grid(
    ui: &mut Ui,
    themes: &[Theme],
    selected_index: usize,
    textures: &mut HashMap<PathBuf, TextureSlot>,
    loader: &AsyncThumbnailLoader,
    palette: &SystemPalette,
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
                        if render_theme_card(ui, theme, is_focused, card_width, card_height, textures, loader, palette).clicked() {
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
    textures: &mut HashMap<PathBuf, TextureSlot>,
    loader: &AsyncThumbnailLoader,
    palette: &SystemPalette,
) -> Response {
    let bg_color = if is_focused {
        Color32::from_rgba_premultiplied(
            palette.selection.0,
            palette.selection.1,
            palette.selection.2,
            220,
        )
    } else {
        Color32::from_rgba_premultiplied(
            palette.lighter_background.0,
            palette.lighter_background.1,
            palette.lighter_background.2,
            180,
        )
    };

    let border_stroke = if is_focused {
        Stroke::new(2.0_f32, Color32::from_rgb(palette.accent.0, palette.accent.1, palette.accent.2))
    } else if theme.is_current {
        Stroke::new(1.5_f32, Color32::from_rgb(palette.green.0, palette.green.1, palette.green.2))
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(palette.selection.0, palette.selection.1, palette.selection.2))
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
                    if let Some(texture) = get_texture(textures, loader, preview_path) {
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
                    ui.colored_label(
                        Color32::from_rgb(palette.foreground.0, palette.foreground.1, palette.foreground.2),
                        &theme.name,
                    );
                    if theme.is_current {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.colored_label(
                                Color32::from_rgb(palette.accent.0, palette.accent.1, palette.accent.2),
                                "✔ Atual",
                            );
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
    textures: &'a mut HashMap<PathBuf, TextureSlot>,
    loader: &AsyncThumbnailLoader,
    path: &Path,
) -> Option<&'a TextureHandle> {
    if !textures.contains_key(path) {
        textures.insert(path.to_path_buf(), TextureSlot::Loading);
        loader.request_load(path.to_path_buf(), 380, 214);
        return None;
    }

    match textures.get(path) {
        Some(TextureSlot::Loaded(handle)) => Some(handle),
        _ => None,
    }
}

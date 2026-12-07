use std::collections::HashMap;
use std::path::PathBuf;
use egui::{Color32, CornerRadius, Frame, Response, Stroke, Ui, Vec2};
use crate::cache::thumbnail::AsyncThumbnailLoader;
use crate::theme::model::Wallpaper;
use crate::ui::themes_view::{get_texture, TextureSlot};

pub fn render_wallpapers_grid(
    ui: &mut Ui,
    wallpapers: &[Wallpaper],
    selected_index: usize,
    textures: &mut HashMap<PathBuf, TextureSlot>,
    loader: &AsyncThumbnailLoader,
) -> Option<usize> {
    let mut clicked_index = None;
    let card_width = 200.0;
    let card_height = 140.0;

    let available_width = ui.available_width();
    let cols = ((available_width / (card_width + 12.0)).floor() as usize).max(1);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("wallpapers_grid")
                .spacing(Vec2::new(12.0, 12.0))
                .show(ui, |ui| {
                    for (i, wp) in wallpapers.iter().enumerate() {
                        let is_focused = i == selected_index;
                        if render_wallpaper_card(ui, wp, is_focused, card_width, card_height, textures, loader).clicked() {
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

fn render_wallpaper_card(
    ui: &mut Ui,
    wallpaper: &Wallpaper,
    is_focused: bool,
    width: f32,
    height: f32,
    textures: &mut HashMap<PathBuf, TextureSlot>,
    loader: &AsyncThumbnailLoader,
) -> Response {
    let bg_color = if is_focused {
        Color32::from_rgb(40, 42, 54)
    } else {
        Color32::from_rgb(26, 27, 38)
    };

    let border_stroke = if is_focused {
        Stroke::new(2.0_f32, Color32::from_rgb(137, 180, 250))
    } else if wallpaper.is_current {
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
                let img_height = 95.0;
                let img_rect = ui.allocate_space(Vec2::new(width, img_height)).1;

                if let Some(texture) = get_texture(textures, loader, &wallpaper.path) {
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
                        Color32::from_rgb(30, 30, 46),
                    );
                }

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(205, 214, 244), &wallpaper.filename);
                    if wallpaper.is_current {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.colored_label(Color32::from_rgb(166, 227, 161), "✔ Ativo");
                        });
                    }
                });
            });
        })
        .response
        .interact(egui::Sense::click())
}

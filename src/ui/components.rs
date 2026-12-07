use egui::{Color32, Response, Ui, Vec2};
use crate::theme::model::ThemeColors;

pub fn color_dot(ui: &mut Ui, color: (u8, u8, u8), radius: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(radius * 2.0), egui::Sense::hover());
    let c = Color32::from_rgb(color.0, color.1, color.2);
    ui.painter().circle_filled(rect.center(), radius, c);
    response
}

pub fn theme_color_swatches(ui: &mut Ui, colors: &ThemeColors) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        for &accent in colors.accents.iter().take(5) {
            color_dot(ui, accent, 4.0);
        }
    });
}

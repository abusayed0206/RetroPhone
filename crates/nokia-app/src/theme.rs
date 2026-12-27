use eframe::egui::{self, Color32};

/// Casing blue, keypad silver and backlight green, after the phones themselves.
pub const CASE: Color32 = Color32::from_rgb(28, 39, 66);
pub const CASE_LIGHT: Color32 = Color32::from_rgb(41, 55, 89);
pub const BEZEL: Color32 = Color32::from_rgb(12, 16, 28);
pub const KEY: Color32 = Color32::from_rgb(205, 211, 220);
pub const KEY_HOVER: Color32 = Color32::from_rgb(230, 234, 240);
pub const INK: Color32 = Color32::from_rgb(22, 28, 44);
pub const LCD: Color32 = Color32::from_rgb(176, 200, 122);
pub const TEXT: Color32 = Color32::from_rgb(232, 236, 244);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(172, 182, 204);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        let visuals = &mut style.visuals;
        visuals.panel_fill = CASE;
        visuals.window_fill = CASE_LIGHT;
        visuals.override_text_color = Some(TEXT);
        visuals.widgets.inactive.weak_bg_fill = CASE_LIGHT;
        visuals.hyperlink_color = LCD;
    });
}

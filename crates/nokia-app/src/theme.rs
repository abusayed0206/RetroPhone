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
/// 1px lines between surfaces, and their hover state.
pub const BORDER: Color32 = Color32::from_rgb(58, 74, 112);
pub const BORDER_HOVER: Color32 = Color32::from_rgb(110, 128, 168);
pub const WARN: Color32 = Color32::from_rgb(232, 184, 96);
/// Page padding and the gap between cards (4/8/12/16/24 scale).
pub const PAGE: i8 = 24;
pub const GAP: f32 = 12.0;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        style.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, Proportional)),
            (TextStyle::Body, FontId::new(14.0, Proportional)),
            (TextStyle::Button, FontId::new(14.0, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (
                TextStyle::Monospace,
                FontId::new(13.0, egui::FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        let visuals = &mut style.visuals;
        visuals.panel_fill = CASE;
        visuals.window_fill = CASE_LIGHT;
        visuals.override_text_color = Some(TEXT);
        visuals.widgets.inactive.weak_bg_fill = CASE_LIGHT;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.corner_radius = egui::CornerRadius::same(6);
        }
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BORDER_HOVER);
        visuals.window_stroke = egui::Stroke::new(1.0, BORDER);
        visuals.window_corner_radius = egui::CornerRadius::same(10);
        visuals.window_shadow = egui::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(40),
        };
        visuals.popup_shadow = visuals.window_shadow;
        visuals.hyperlink_color = LCD;
    });
}

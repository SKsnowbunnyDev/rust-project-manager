use eframe::egui::{self, Color32, Stroke, vec2};

pub(crate) const BACKGROUND: Color32 = Color32::from_rgb(14, 17, 28);
pub(crate) const SURFACE: Color32 = Color32::from_rgb(20, 24, 38);
pub(crate) const RAISED: Color32 = Color32::from_rgb(27, 32, 48);
pub(crate) const RAIL: Color32 = Color32::from_rgb(8, 10, 17);
pub(crate) const BORDER: Color32 = Color32::from_rgb(39, 45, 62);
pub(crate) const TEXT: Color32 = Color32::from_rgb(232, 236, 245);
pub(crate) const MUTED: Color32 = Color32::from_rgb(133, 143, 163);
pub(crate) const ACCENT: Color32 = Color32::from_rgb(18, 186, 190);
pub(crate) const SUCCESS: Color32 = Color32::from_rgb(74, 205, 142);
pub(crate) const WARNING: Color32 = Color32::from_rgb(244, 182, 87);

pub(crate) fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = BACKGROUND;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = RAIL;
    style.visuals.faint_bg_color = RAISED;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.widgets.noninteractive.bg_fill = BACKGROUND;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.inactive.bg_fill = RAISED;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, MUTED);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 48, 65);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(25, 82, 91);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.spacing.item_spacing = vec2(8.0, 7.0);
    style.spacing.button_padding = vec2(10.0, 5.0);
    ctx.set_style(style);
}

use super::{ACCENT_STRONG, BG_TOP, DANGER, INK, PANEL, PANEL_HOVER, SURFACE};
use eframe::egui::{self, Color32};

pub fn install_light_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.widgets.noninteractive.fg_stroke.color = INK;
    visuals.widgets.inactive.fg_stroke.color = INK;
    visuals.widgets.hovered.fg_stroke.color = INK;
    visuals.widgets.active.fg_stroke.color = INK;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.inactive.bg_fill = Color32::WHITE;
    visuals.widgets.hovered.bg_fill = PANEL_HOVER;
    visuals.widgets.active.bg_fill = SURFACE;
    visuals.extreme_bg_color = PANEL;
    visuals.faint_bg_color = SURFACE;
    visuals.window_fill = BG_TOP;
    visuals.panel_fill = PANEL;
    visuals.selection.bg_fill = ACCENT_STRONG;
    visuals.hyperlink_color = ACCENT_STRONG;
    visuals.warn_fg_color = DANGER;
    visuals.error_fg_color = DANGER;
    ctx.set_visuals(visuals);
}

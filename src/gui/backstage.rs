use eframe::egui::{self, FontFamily, RichText, Ui};

use super::widgets::{chip_button, ghost_button, tip};
use super::{is_valid_fill_color, section, Fill, Target, VertifyApp, DANGER, INK, INK_MUTED};

pub fn draw_backstage_panel(ui: &mut Ui, app: &mut VertifyApp) {
    ui.label(
        RichText::new("Encode & frame")
            .family(FontFamily::Name("syne".into()))
            .size(18.0)
            .color(INK),
    );
    ui.label(
        RichText::new("Applies on the next export")
            .size(12.0)
            .color(INK_MUTED),
    );
    egui::ScrollArea::vertical().show(ui, |ui| {
        section(ui, "Target");
        ui.horizontal_wrapped(|ui| {
            for (label, val, tip_text) in [
                ("Auto", Target::Auto, "Auto flip orientation"),
                ("9:16", Target::Vertical, "Force vertical"),
                ("16:9", Target::Horizontal, "Force horizontal"),
            ] {
                if chip_button(ui, label, app.to == val, tip_text).clicked() {
                    app.to = val;
                    app.touch_settings();
                }
            }
            if ghost_button(ui, "Swap", "Swap 9:16 / 16:9").clicked() {
                app.swap_target();
                app.touch_settings();
            }
        });
        section(ui, "Long edge");
        ui.horizontal_wrapped(|ui| {
            for s in [1080_u32, 1920, 2560, 3840] {
                if chip_button(ui, &s.to_string(), app.size == s, "").clicked() {
                    app.size = s;
                    app.custom_size_input = s.to_string();
                    app.touch_settings();
                }
            }
        });
        ui.horizontal(|ui| {
            ui.scope(|ui| {
                ui.set_max_width(120.0);
                let r = ui.text_edit_singleline(&mut app.custom_size_input);
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Custom long edge")
                });
                if r.has_focus() && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
                    apply_custom_size(app);
                }
                tip(&r, "Enter to apply custom long edge");
            });
            if ghost_button(ui, "Apply", "Apply custom size").clicked() {
                apply_custom_size(app);
            }
        });
        if app.fill == Fill::Blur {
            section(ui, "Blur strength");
            let r = ui.add(
                egui::Slider::new(&mut app.blur, 5..=80)
                    .suffix(" px")
                    .text("Blur strength"),
            );
            if r.changed() {
                app.touch_settings();
            }
        } else {
            section(ui, "Bar color");
            let r = ui.text_edit_singleline(&mut app.color);
            r.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Bar color")
            });
            if r.changed() {
                app.touch_settings();
            }
            if !is_valid_fill_color(&app.color) {
                ui.colored_label(DANGER, "Invalid color");
            }
        }
        section(ui, "Quality");
        let crf = ui.add(
            egui::Slider::new(&mut app.crf, 16..=28).text("CRF quality"),
        );
        crf.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Slider, true, "CRF quality")
        });
        if crf.changed()
        {
            app.touch_settings();
        }
        if ui.checkbox(&mut app.fast, "Fast encode").changed() {
            app.touch_settings();
        }
        if ui
            .checkbox(&mut app.overwrite, "Overwrite existing")
            .changed()
        {
            app.touch_settings();
        }
        ui.horizontal(|ui| {
            if ghost_button(ui, "Copy cmd", "Copy ffmpeg command").clicked() {
                app.copy_ffmpeg_command(ui.ctx());
            }
            if ghost_button(ui, "Reset", "Reset backstage defaults").clicked() {
                app.reset_backstage_defaults();
            }
            if ghost_button(ui, "Close", "Close settings").clicked() {
                app.backstage_open = false;
            }
        });
    });
}

fn apply_custom_size(app: &mut VertifyApp) {
    if let Ok(v) = app.custom_size_input.trim().parse::<u32>() {
        if v >= 240 {
            app.size = v & !1;
            app.custom_size_input = app.size.to_string();
            app.touch_settings();
        }
    }
}

use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke};

use crate::theme;

use super::super::ProjectManager;

pub(super) fn render(manager: &mut ProjectManager, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(Margin::symmetric(26, 22)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("COMMAND CENTER")
                            .size(10.0)
                            .strong()
                            .color(theme::ACCENT),
                    );
                    ui.heading("Output");
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Clear output").clicked() {
                        manager.output.clear();
                    }
                    if manager.project.is_some() && ui.button("Open folder").clicked() {
                        manager.open_project_folder();
                    }
                });
            });

            if let Some(project) = manager.project.as_ref() {
                ui.label(
                    RichText::new(project.path.display().to_string())
                        .size(11.0)
                        .color(theme::MUTED),
                );
            } else {
                ui.label(RichText::new("No active project").color(theme::MUTED));
            }

            ui.add_space(14.0);
            egui::Frame::group(ui.style())
                .fill(theme::RAIL)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("command_output")
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut manager.output)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_rows(20)
                                    .desired_width(f32::INFINITY)
                                    .code_editor(),
                            );
                        });
                });
        });
}

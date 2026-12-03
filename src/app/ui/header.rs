use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke};

use crate::theme;

use super::super::ProjectManager;
use super::widgets::status_pill;

pub(super) fn render(manager: &mut ProjectManager, ctx: &egui::Context) {
    egui::TopBottomPanel::top("app_header")
        .exact_height(66.0)
        .frame(
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(Margin::symmetric(20, 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("R").size(22.0).strong().color(theme::ACCENT));
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(
                            manager
                                .project
                                .as_ref()
                                .and_then(|project| project.path.file_name())
                                .and_then(|name| name.to_str())
                                .unwrap_or("Workspace"),
                        )
                        .size(16.0)
                        .strong(),
                    );
                    ui.label(
                        RichText::new(manager.catalog_root.display().to_string())
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    status_pill(ui, &manager.status, manager.running, manager.scanning);
                    if manager.project.is_some()
                        && ui
                            .button(RichText::new("Open folder").color(theme::MUTED))
                            .clicked()
                    {
                        manager.open_project_folder();
                    }
                });
            });
        });
}

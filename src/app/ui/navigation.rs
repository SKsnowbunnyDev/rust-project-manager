use eframe::egui::{self, Align, Layout, Margin, Stroke};

use crate::theme;

use super::super::{ProjectManager, View};
use super::widgets::nav_button;

pub(super) fn render(manager: &mut ProjectManager, ctx: &egui::Context) {
    egui::SidePanel::left("navigation")
        .exact_width(70.0)
        .frame(
            egui::Frame::new()
                .fill(theme::RAIL)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(Margin::symmetric(9, 14)),
        )
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(5.0);
                nav_button(
                    ui,
                    "▦",
                    "Projects",
                    manager.view == View::Projects,
                    || manager.view = View::Projects,
                );
                ui.add_space(8.0);
                nav_button(ui, ">_", "Output", manager.view == View::Output, || {
                    manager.view = View::Output
                });
            });

            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                ui.label(egui::RichText::new("0.2").size(10.0).color(theme::MUTED));
                ui.add_space(8.0);
                nav_button(ui, "⌂", "Choose workspace folder", false, || {
                    manager.choose_catalog_root()
                });
            });
        });
}

use eframe::egui::{self, Align2, Margin, RichText, Vec2};

use crate::catalog::ProjectKind;

use super::super::ProjectManager;

pub(super) fn render(manager: &mut ProjectManager, ctx: &egui::Context) {
    let mut open = manager.show_create_project;
    let mut should_close = false;
    egui::Window::new("Create new project")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(egui::Frame::window(&ctx.style()).inner_margin(Margin::same(18)))
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_min_width(420.0);
            ui.label("Choose a starter template and project location.");
            ui.add_space(8.0);
            egui::ComboBox::from_id_salt("project_template")
                .selected_text(manager.create_kind.label())
                .show_ui(ui, |ui| {
                    for kind in ProjectKind::creatable() {
                        ui.selectable_value(&mut manager.create_kind, *kind, kind.label());
                    }
                });
            ui.add_space(8.0);
            ui.label("PROJECT NAME");
            ui.text_edit_singleline(&mut manager.project_name);
            ui.add_space(6.0);
            ui.label("PARENT FOLDER");
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut manager.project_parent)
                        .desired_width(f32::INFINITY),
                );
                if ui.button("Browse").clicked() {
                    if let Some(folder) = rfd::FileDialog::new()
                        .set_title("Choose where to create the project")
                        .pick_folder()
                    {
                        manager.project_parent = folder.display().to_string();
                    }
                }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    should_close = true;
                }
                if ui
                    .button(RichText::new("Create project").strong())
                    .clicked()
                {
                    should_close = manager.create_project();
                }
            });
        });
    manager.show_create_project = open && !should_close;
}

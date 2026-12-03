use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke, vec2};

use crate::{
    catalog::{ProjectInfo, ProjectKind},
    theme, toolchains,
};

use super::super::ProjectManager;
use super::widgets::{compact_path, filter_chip, header_cell, modified_label, stat_card};

pub(super) fn render(manager: &mut ProjectManager, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(Margin::symmetric(20, 16)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("projects_page")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    render_title(manager, ui);
                    ui.add_space(10.0);
                    render_summary(manager, ui);
                    ui.add_space(10.0);
                    render_search_and_filters(manager, ui);
                    ui.add_space(8.0);
                    render_actions(manager, ui);
                    ui.add_space(10.0);
                    render_project_table(manager, ui);
                });
        });
}

fn render_title(manager: &mut ProjectManager, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("WORKSPACE")
                    .size(10.0)
                    .strong()
                    .color(theme::ACCENT),
            );
            ui.heading("Projects");
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add_enabled(!manager.scanning, egui::Button::new("↻  Refresh"))
                .clicked()
            {
                manager.refresh_projects();
            }
            if ui
                .button(RichText::new("+  New project").strong())
                .clicked()
            {
                manager.show_create_project = true;
            }
            if ui.button("Open project…").clicked() {
                manager.open_project();
            }
            if ui.button("Choose folder").clicked() {
                manager.choose_catalog_root();
            }
        });
    });
}

fn render_summary(manager: &ProjectManager, ui: &mut egui::Ui) {
    let languages = ProjectKind::all()
        .iter()
        .filter(|kind| {
            manager
                .projects
                .iter()
                .any(|project| project.kind == **kind)
        })
        .count();
    let active_name = manager
        .project
        .as_ref()
        .and_then(|project| project.path.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("None");
    let active_detail = manager
        .project
        .as_ref()
        .map(|project| project.kind.label())
        .unwrap_or("Select a project to get started");

    ui.horizontal(|ui| {
        let card_width = (ui.available_width() - 18.0) / 3.0;
        stat_card(
            ui,
            card_width,
            "PROJECTS",
            &manager.projects.len().to_string(),
            "Discovered in this workspace",
            theme::ACCENT,
        );
        stat_card(
            ui,
            card_width,
            "LANGUAGES",
            &languages.to_string(),
            "Detected project types",
            theme::SUCCESS,
        );
        stat_card(
            ui,
            card_width,
            "ACTIVE PROJECT",
            active_name,
            active_detail,
            theme::WARNING,
        );
    });
}

fn render_search_and_filters(manager: &mut ProjectManager, ui: &mut egui::Ui) {
    ui.add(
        egui::TextEdit::singleline(&mut manager.project_filter)
            .hint_text("  Search projects by name, language, or path…")
            .desired_width(f32::INFINITY),
    );
    ui.add_space(6.0);

    let kinds: Vec<_> = ProjectKind::all()
        .iter()
        .filter_map(|kind| {
            let count = manager
                .projects
                .iter()
                .filter(|project| project.kind == *kind)
                .count();
            (count > 0).then_some((*kind, count))
        })
        .collect();

    ui.horizontal_wrapped(|ui| {
        let all_selected = manager.project_kind_filter.is_none();
        if filter_chip(
            ui,
            &format!("All  {}", manager.projects.len()),
            all_selected,
        )
        .clicked()
        {
            manager.project_kind_filter = None;
        }

        for (kind, count) in kinds {
            let selected = manager.project_kind_filter == Some(kind);
            if filter_chip(ui, &format!("{}  {}", kind.label(), count), selected).clicked() {
                manager.project_kind_filter = if selected { None } else { Some(kind) };
            }
        }
    });
}

fn render_actions(manager: &mut ProjectManager, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        let actions = manager
            .project
            .as_ref()
            .map(toolchains::actions)
            .unwrap_or_default();
        let enabled = !actions.is_empty() && !manager.running;
        ui.add_enabled_ui(enabled, |ui| {
            for action in actions {
                if ui.button(action.label()).clicked() {
                    manager.run_project_action(action);
                }
            }
        });
        if manager.running
            && ui
                .button(RichText::new("Stop").color(theme::WARNING))
                .clicked()
        {
            manager.stop_process();
        }
    });
}

fn render_project_table(manager: &mut ProjectManager, ui: &mut egui::Ui) {
    let filter = manager.project_filter.to_lowercase();
    let kind_filter = manager.project_kind_filter;
    let projects: Vec<_> = manager
        .projects
        .iter()
        .filter(|project| {
            kind_filter.is_none_or(|kind| kind == project.kind)
                && (filter.is_empty()
                    || project
                        .path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.to_lowercase().contains(&filter))
                    || project
                        .path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&filter)
                    || project.kind.label().to_lowercase().contains(&filter))
        })
        .cloned()
        .collect();

    ui.horizontal(|ui| {
        let width = (ui.available_width() - ui.spacing().item_spacing.x * 3.0).max(0.0);
        header_cell(ui, width * 0.43, "PROJECT");
        header_cell(ui, width * 0.29, "LOCATION");
        header_cell(ui, width * 0.14, "UPDATED");
        header_cell(ui, width * 0.14, "STATUS");
    });
    ui.add_space(5.0);
    ui.separator();
    ui.add_space(4.0);

    if projects.is_empty() {
        render_empty_state(manager, ui);
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("project_table")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for project in projects {
                render_project_row(manager, ui, &project);
                ui.add_space(4.0);
            }
        });
}

fn render_project_row(manager: &mut ProjectManager, ui: &mut egui::Ui, project: &ProjectInfo) {
    let active = manager
        .project
        .as_ref()
        .is_some_and(|current| current.path == project.path);
    let name = project
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Project");
    let mut open_project = false;
    let row_width = ui.available_width();

    egui::Frame::group(ui.style())
        .fill(if active {
            theme::RAISED
        } else {
            theme::SURFACE
        })
        .stroke(Stroke::new(
            1.0_f32,
            if active { theme::ACCENT } else { theme::BORDER },
        ))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_min_width((row_width - 20.0).max(0.0));
            let width = (ui.available_width() - ui.spacing().item_spacing.x * 3.0).max(0.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(width * 0.43, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add_sized(
                            [28.0, 28.0],
                            egui::Button::new(
                                RichText::new(project.kind.icon())
                                    .size(12.0)
                                    .strong()
                                    .color(theme::ACCENT),
                            )
                            .fill(theme::BACKGROUND),
                        );
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).strong());
                            ui.label(
                                RichText::new(project.kind.label())
                                    .size(10.0)
                                    .color(theme::MUTED),
                            );
                        });
                    },
                );

                ui.allocate_ui_with_layout(
                    vec2(width * 0.29, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(compact_path(&project.path))
                                .size(11.0)
                                .color(theme::MUTED),
                        )
                        .on_hover_text(project.path.display().to_string());
                    },
                );

                ui.allocate_ui_with_layout(
                    vec2(width * 0.14, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(modified_label(project))
                                .size(11.0)
                                .color(theme::MUTED),
                        );
                    },
                );

                ui.allocate_ui_with_layout(
                    vec2(width * 0.14, 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        if active {
                            ui.colored_label(theme::ACCENT, "ACTIVE");
                        } else if ui.button("Open").clicked() {
                            open_project = true;
                        }
                    },
                );
            });
        });

    if open_project && !manager.running {
        manager.set_project(project.clone());
    }
}

fn render_empty_state(manager: &mut ProjectManager, ui: &mut egui::Ui) {
    let no_projects = manager.projects.is_empty();
    ui.add_space(24.0);
    egui::Frame::group(ui.style())
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .inner_margin(Margin::symmetric(20, 26))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("▦").size(32.0).color(theme::ACCENT));
                ui.add_space(8.0);
                ui.heading(if no_projects {
                    "No supported projects found"
                } else {
                    "No matching projects"
                });
                ui.label(
                    RichText::new(if no_projects {
                        "Choose a workspace folder to find supported projects."
                    } else {
                        "Try a different search or language filter."
                    })
                    .color(theme::MUTED),
                );
                ui.add_space(12.0);
                if no_projects && ui.button("Choose workspace folder").clicked() {
                    manager.choose_catalog_root();
                }
            });
        });
}

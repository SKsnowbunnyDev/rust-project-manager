use std::{path::Path, time::SystemTime};

use eframe::egui::{self, Align, Align2, Layout, Margin, RichText, Stroke, Vec2, vec2};

use crate::{
    catalog::{ProjectInfo, ProjectKind},
    theme, toolchains,
};

use super::{ProjectManager, View};

impl ProjectManager {
    pub(super) fn render(&mut self, ctx: &egui::Context) {
        self.render_header(ctx);
        self.render_navigation(ctx);

        match self.view {
            View::Projects => self.render_projects(ctx),
            View::Output => self.render_output(ctx),
        }

        if self.show_create_project {
            self.render_create_dialog(ctx);
        }
    }

    fn render_header(&mut self, ctx: &egui::Context) {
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
                                self.project
                                    .as_ref()
                                    .and_then(|project| project.path.file_name())
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("Rust workspace"),
                            )
                            .size(16.0)
                            .strong(),
                        );
                        ui.label(
                            RichText::new(self.catalog_root.display().to_string())
                                .size(11.0)
                                .color(theme::MUTED),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        status_pill(ui, &self.status, self.running, self.scanning);
                        if self.project.is_some()
                            && ui
                                .button(RichText::new("Open folder").color(theme::MUTED))
                                .clicked()
                        {
                            self.open_project_folder();
                        }
                    });
                });
            });
    }

    fn render_navigation(&mut self, ctx: &egui::Context) {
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
                    nav_button(ui, "▦", "Projects", self.view == View::Projects, || {
                        self.view = View::Projects
                    });
                    ui.add_space(8.0);
                    nav_button(ui, ">_", "Output", self.view == View::Output, || {
                        self.view = View::Output
                    });
                });

                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.label(RichText::new("0.2").size(10.0).color(theme::MUTED));
                    ui.add_space(8.0);
                    nav_button(ui, "⌂", "Choose workspace folder", false, || {
                        self.choose_catalog_root()
                    });
                });
            });
    }

    fn render_projects(&mut self, ctx: &egui::Context) {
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
                            RichText::new("WORKSPACE")
                                .size(10.0)
                                .strong()
                                .color(theme::ACCENT),
                        );
                        ui.heading("Projects");
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(!self.scanning, egui::Button::new("↻  Refresh"))
                            .clicked()
                        {
                            self.refresh_projects();
                        }
                        if ui
                            .button(RichText::new("+  New project").strong())
                            .clicked()
                        {
                            self.show_create_project = true;
                        }
                        if ui.button("Open project…").clicked() {
                            self.open_project();
                        }
                        if ui.button("Choose folder").clicked() {
                            self.choose_catalog_root();
                        }
                    });
                });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} projects", self.projects.len()))
                            .size(12.0)
                            .color(theme::MUTED),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Search by project name or path")
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                });
                ui.add(
                    egui::TextEdit::singleline(&mut self.project_filter)
                        .hint_text("  Search projects…")
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(12.0);
                self.render_cargo_actions(ui);
                ui.add_space(14.0);
                self.render_project_table(ui);
            });
    }

    fn render_cargo_actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let actions = self
                .project
                .as_ref()
                .map(toolchains::actions)
                .unwrap_or_default();
            let enabled = !actions.is_empty() && !self.running;
            ui.add_enabled_ui(enabled, |ui| {
                for action in actions {
                    if ui.button(action.label()).clicked() {
                        self.run_project_action(action);
                    }
                }
            });
            if self.running
                && ui
                    .button(RichText::new("Stop").color(theme::WARNING))
                    .clicked()
            {
                self.stop_process();
            }
        });
    }

    fn render_project_table(&mut self, ui: &mut egui::Ui) {
        let filter = self.project_filter.to_lowercase();
        let projects: Vec<_> = self
            .projects
            .iter()
            .filter(|project| {
                filter.is_empty()
                    || project
                        .path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.to_lowercase().contains(&filter))
                    || project.path.to_string_lossy().to_lowercase().contains(&filter)
            })
            .cloned()
            .collect();

        let width = ui.available_width();
        ui.horizontal(|ui| {
            header_cell(ui, width * 0.43, "PROJECT");
            header_cell(ui, width * 0.29, "LOCATION");
            header_cell(ui, width * 0.14, "UPDATED");
            header_cell(ui, width * 0.14, "STATUS");
        });
        ui.add_space(5.0);
        ui.separator();
        ui.add_space(4.0);

        if projects.is_empty() {
            self.render_empty_state(ui);
            return;
        }

        egui::ScrollArea::vertical()
            .id_salt("project_table")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for project in projects {
                    self.render_project_row(ui, &project);
                    ui.add_space(5.0);
                }
            });
    }

    fn render_project_row(&mut self, ui: &mut egui::Ui, project: &ProjectInfo) {
        let active = self
            .project
            .as_ref()
            .is_some_and(|current| current.path == project.path);
        let name = project
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Project");
        let mut open_project = false;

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
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                let width = ui.available_width();
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(width * 0.43, 42.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add_sized(
                                [32.0, 32.0],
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
                                ui.label(RichText::new(project.kind.label()).size(10.0).color(theme::MUTED));
                            });
                        },
                    );

                    ui.allocate_ui_with_layout(
                        vec2(width * 0.29, 42.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let location = compact_path(&project.path);
                            ui.label(RichText::new(location).size(11.0).color(theme::MUTED))
                                .on_hover_text(project.path.display().to_string());
                        },
                    );

                    ui.allocate_ui_with_layout(
                        vec2(width * 0.14, 42.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(
                                RichText::new(modified_label(&project.path))
                                    .size(11.0)
                                    .color(theme::MUTED),
                            );
                        },
                    );

                    ui.allocate_ui_with_layout(
                        vec2(width * 0.14, 42.0),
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

        if open_project && !self.running {
                self.set_project(project.clone());
        }
    }

    fn render_empty_state(&mut self, ui: &mut egui::Ui) {
        ui.add_space(36.0);
        egui::Frame::group(ui.style())
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(Margin::symmetric(20, 26))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("▦").size(32.0).color(theme::ACCENT));
                    ui.add_space(8.0);
                    ui.heading(if self.project_filter.is_empty() {
                        "No supported projects found"
                    } else {
                        "No matching projects"
                    });
                    ui.label(
                        RichText::new(if self.project_filter.is_empty() {
                            "Choose a workspace folder to find supported projects."
                        } else {
                            "Try a different search term."
                        })
                        .color(theme::MUTED),
                    );
                    ui.add_space(12.0);
                    if self.project_filter.is_empty()
                        && ui.button("Choose workspace folder").clicked()
                    {
                        self.choose_catalog_root();
                    }
                });
            });
    }

    fn render_output(&mut self, ctx: &egui::Context) {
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
                            self.output.clear();
                        }
                        if self.project.is_some() && ui.button("Open folder").clicked() {
                            self.open_project_folder();
                        }
                    });
                });

                if let Some(project) = self.project.as_ref() {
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
                                    egui::TextEdit::multiline(&mut self.output)
                                        .font(egui::TextStyle::Monospace)
                                        .desired_rows(28)
                                        .desired_width(f32::INFINITY)
                                        .code_editor(),
                                );
                            });
                    });
            });
    }

    fn render_create_dialog(&mut self, ctx: &egui::Context) {
        let mut open = self.show_create_project;
        let mut should_close = false;
        egui::Window::new("Create new project")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.label("Choose a starter template and project location.");
                ui.add_space(8.0);
                egui::ComboBox::from_id_salt("project_template")
                    .selected_text(self.create_kind.label())
                    .show_ui(ui, |ui| {
                        for kind in ProjectKind::creatable() {
                            ui.selectable_value(
                                &mut self.create_kind,
                                *kind,
                                kind.label(),
                            );
                        }
                    });
                ui.add_space(8.0);
                ui.label("PROJECT NAME");
                ui.text_edit_singleline(&mut self.project_name);
                ui.add_space(6.0);
                ui.label("PARENT FOLDER");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.project_parent)
                            .desired_width(f32::INFINITY),
                    );
                    if ui.button("Browse").clicked() {
                        if let Some(folder) = rfd::FileDialog::new()
                            .set_title("Choose where to create the project")
                            .pick_folder()
                        {
                            self.project_parent = folder.display().to_string();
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
                        should_close = self.create_project();
                    }
                });
            });
        self.show_create_project = open && !should_close;
    }
}

fn nav_button(ui: &mut egui::Ui, icon: &str, hint: &str, selected: bool, action: impl FnOnce()) {
    let fill = if selected {
        egui::Color32::from_rgb(22, 48, 58)
    } else {
        theme::RAIL
    };
    if ui
        .add_sized(
            [48.0, 46.0],
            egui::Button::new(RichText::new(icon).size(19.0).color(if selected {
                theme::ACCENT
            } else {
                theme::MUTED
            }))
            .fill(fill),
        )
        .on_hover_text(hint)
        .clicked()
    {
        action();
    }
}

fn status_pill(ui: &mut egui::Ui, status: &str, running: bool, scanning: bool) {
    let (dot, color) = if running || scanning {
        ("●", theme::WARNING)
    } else {
        ("●", theme::SUCCESS)
    };
    ui.label(RichText::new(dot).color(color).size(11.0));
    ui.label(RichText::new(status).size(11.0).color(theme::MUTED));
}

fn header_cell(ui: &mut egui::Ui, width: f32, text: &str) {
    ui.add_sized(
        [width, 23.0],
        egui::Label::new(RichText::new(text).size(10.0).strong().color(theme::MUTED)),
    );
}

fn compact_path(path: &Path) -> String {
    let display = path.display().to_string();
    if display.chars().count() <= 38 {
        return display;
    }
    let tail: String = display
        .chars()
        .rev()
        .take(35)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("…{tail}")
}

fn modified_label(project: &Path) -> String {
    let Ok(modified) =
        std::fs::metadata(project.join("Cargo.toml")).and_then(|metadata| metadata.modified())
    else {
        return "—".into();
    };
    let Ok(age) = SystemTime::now().duration_since(modified) else {
        return "—".into();
    };

    if age < std::time::Duration::from_secs(60) {
        "Just now".into()
    } else if age < std::time::Duration::from_secs(60 * 60) {
        format!("{}m ago", age.as_secs() / 60)
    } else if age < std::time::Duration::from_secs(60 * 60 * 24) {
        format!("{}h ago", age.as_secs() / 3600)
    } else {
        format!("{}d ago", age.as_secs() / 86400)
    }
}

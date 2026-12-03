use std::{fs, path::Path, time::SystemTime};

use eframe::egui::{self, RichText, Stroke};

use crate::{
    catalog::{ProjectInfo, ProjectKind},
    theme,
};

pub(super) fn nav_button(
    ui: &mut egui::Ui,
    icon: &str,
    hint: &str,
    selected: bool,
    action: impl FnOnce(),
) {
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

pub(super) fn status_pill(ui: &mut egui::Ui, status: &str, running: bool, scanning: bool) {
    let color = if running || scanning {
        theme::WARNING
    } else {
        theme::SUCCESS
    };
    ui.label(RichText::new("●").color(color).size(11.0));
    ui.label(RichText::new(status).size(11.0).color(theme::MUTED));
}

pub(super) fn header_cell(ui: &mut egui::Ui, width: f32, text: &str) {
    ui.add_sized(
        [width, 23.0],
        egui::Label::new(RichText::new(text).size(10.0).strong().color(theme::MUTED)),
    );
}

pub(super) fn filter_chip(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let text = if selected {
        RichText::new(text).strong().color(theme::ACCENT)
    } else {
        RichText::new(text).color(theme::MUTED)
    };
    ui.add(
        egui::Button::new(text)
            .fill(if selected {
                egui::Color32::from_rgb(22, 48, 58)
            } else {
                theme::SURFACE
            })
            .stroke(Stroke::new(
                1.0_f32,
                if selected {
                    theme::ACCENT
                } else {
                    theme::BORDER
                },
            )),
    )
}

pub(super) fn stat_card(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    value: &str,
    detail: &str,
    accent: egui::Color32,
) {
    egui::Frame::group(ui.style())
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(0.0));
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(9.0).strong().color(theme::MUTED));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(value).size(18.0).strong().color(accent));
                    ui.add_space(4.0);
                    ui.label(RichText::new(detail).size(10.0).color(theme::MUTED));
                });
            });
        });
}

pub(super) fn compact_path(path: &Path) -> String {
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

pub(super) fn modified_label(project: &ProjectInfo) -> String {
    let markers: &[&str] = match project.kind {
        ProjectKind::Rust => &["Cargo.toml"],
        ProjectKind::Python => &[
            "pyproject.toml",
            "setup.py",
            "setup.cfg",
            "requirements.txt",
            "main.py",
        ],
        ProjectKind::Node => &["package.json"],
        ProjectKind::Go => &["go.mod"],
        ProjectKind::DotNet => &["project.csproj", "project.sln"],
        ProjectKind::Maven => &["pom.xml"],
        ProjectKind::Gradle => &["build.gradle", "build.gradle.kts"],
        ProjectKind::CMake => &["CMakeLists.txt"],
    };
    let marker = markers
        .iter()
        .map(|marker| project.path.join(marker))
        .find(|marker| marker.is_file())
        .or_else(|| {
            if project.kind == ProjectKind::DotNet {
                fs::read_dir(&project.path)
                    .ok()?
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .find(|path| {
                        matches!(
                            path.extension().and_then(|extension| extension.to_str()),
                            Some("csproj" | "sln" | "slnx")
                        )
                    })
            } else {
                None
            }
        });
    let Some(marker) = marker else {
        return "—".into();
    };
    let Ok(modified) = fs::metadata(marker).and_then(|metadata| metadata.modified()) else {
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

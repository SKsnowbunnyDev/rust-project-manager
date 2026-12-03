use eframe::egui;
use std::{
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};

use crate::{
    catalog::{self, ProjectInfo, ProjectKind},
    theme, toolchains,
    toolchains::ProjectAction,
};

mod ui;

const CATALOG_ROOT_KEY: &str = "catalog_root";
const ACTIVE_PROJECT_KEY: &str = "active_project";

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Projects,
    Output,
}

pub(crate) struct ProjectManager {
    project: Option<ProjectInfo>,
    catalog_root: PathBuf,
    projects: Vec<ProjectInfo>,
    project_filter: String,
    project_kind_filter: Option<ProjectKind>,
    scanning: bool,
    scan_tx: Sender<(PathBuf, Result<Vec<ProjectInfo>, String>)>,
    scan_rx: Receiver<(PathBuf, Result<Vec<ProjectInfo>, String>)>,
    project_name: String,
    project_parent: String,
    create_kind: ProjectKind,
    show_create_project: bool,
    view: View,
    output: String,
    running: bool,
    process: Option<Child>,
    tx: Sender<String>,
    rx: Receiver<String>,
    status: String,
}

impl ProjectManager {
    fn with_saved_state(saved_root: Option<String>, saved_project: Option<String>) -> Self {
        let (tx, rx) = mpsc::channel();
        let (scan_tx, scan_rx) = mpsc::channel();
        let current_dir = std::env::current_dir().unwrap_or_default();
        let catalog_root = saved_root
            .filter(|root| !root.trim().is_empty())
            .map(PathBuf::from)
            .filter(|root| root.is_dir())
            .unwrap_or_else(|| current_dir.clone());

        let mut manager = Self {
            project: None,
            catalog_root: catalog_root.clone(),
            projects: Vec::new(),
            project_filter: String::new(),
            project_kind_filter: None,
            scanning: false,
            scan_tx,
            scan_rx,
            project_name: "my-rust-app".into(),
            project_parent: catalog_root.display().to_string(),
            create_kind: ProjectKind::Rust,
            show_create_project: false,
            view: View::Projects,
            output: String::new(),
            running: false,
            process: None,
            tx,
            rx,
            status: "Ready".into(),
        };
        manager.project = saved_project
            .filter(|project| !project.trim().is_empty())
            .map(PathBuf::from)
            .and_then(|project| catalog::detect_project(&project));
        manager.refresh_projects();
        manager
    }

    fn refresh_projects(&mut self) {
        if self.scanning {
            return;
        }

        let root = self.catalog_root.clone();
        let tx = self.scan_tx.clone();
        self.scanning = true;
        self.status = "Scanning for projects".into();

        thread::spawn(move || {
            let result = catalog::scan_projects(&root)
                .map_err(|error| format!("Could not scan {}: {error}", root.display()));
            let _ = tx.send((root, result));
        });
    }

    fn choose_catalog_root(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Choose a folder to search for projects")
            .pick_folder()
        {
            self.set_catalog_root(folder);
        }
    }

    fn set_catalog_root(&mut self, root: PathBuf) {
        if self.catalog_root != root {
            self.catalog_root = root;
            self.project_parent = self.catalog_root.display().to_string();
            self.projects.clear();
            self.project_filter.clear();
            self.project_kind_filter = None;
            self.refresh_projects();
        }
    }

    fn add_project_to_catalog(&mut self, project: &ProjectInfo) {
        if !self.projects.iter().any(|known| known.path == project.path) {
            self.projects.push(project.clone());
            self.projects
                .sort_by_key(|info| info.path.to_string_lossy().to_lowercase());
        }
    }

    fn add_output(&mut self, text: impl AsRef<str>) {
        self.output.push_str(text.as_ref());
        if self.output.len() > 100_000 {
            self.output = self
                .output
                .chars()
                .rev()
                .take(100_000)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
        }
    }

    fn set_project(&mut self, project: ProjectInfo) {
        self.add_project_to_catalog(&project);
        self.project = Some(project);
        self.output.clear();
        self.view = View::Projects;
        self.status = "Project opened".into();
    }

    fn run_project_action(&mut self, action: ProjectAction) {
        if self.running {
            self.add_output("\nA command is already running.\n");
            return;
        }

        let Some(project) = self.project.clone() else {
            self.add_output("\nOpen or create a project first.\n");
            return;
        };

        let Some(spec) = toolchains::command_for(&project, action) else {
            self.add_output(&format!(
                "\n{} does not support the {} action.\n",
                project.kind.label(),
                action.label()
            ));
            return;
        };

        let mut command = if spec.batch_file {
            let mut command = Command::new("cmd.exe");
            command.args(["/D", "/C"]).arg(&spec.program);
            command
        } else {
            Command::new(&spec.program)
        };
        command
            .current_dir(&project.path)
            .args(&spec.args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let display_command = std::iter::once(spec.program.as_str())
            .chain(spec.args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ");

        match command.spawn() {
            Ok(mut child) => {
                let output = child.stdout.take();
                let error = child.stderr.take();
                let tx = self.tx.clone();

                if let Some(output) = output {
                    let tx = tx.clone();
                    thread::spawn(move || {
                        for line in BufReader::new(output).lines().map_while(Result::ok) {
                            let _ = tx.send(format!("{line}\n"));
                        }
                    });
                }

                if let Some(error) = error {
                    thread::spawn(move || {
                        for line in BufReader::new(error).lines().map_while(Result::ok) {
                            let _ = tx.send(format!("{line}\n"));
                        }
                    });
                }

                self.process = Some(child);
                self.running = true;
                self.status = format!("Running {} {}", project.kind.label(), action.label());
                self.add_output(&format!("\n> {display_command}\n"));
                self.view = View::Output;
            }
            Err(error) => {
                self.add_output(&format!("\nFailed to start {display_command}: {error}\n"));
            }
        }
    }

    fn stop_process(&mut self) {
        let Some(mut child) = self.process.take() else {
            return;
        };

        match child.kill() {
            Ok(_) => {
                let _ = child.wait();
                self.running = false;
                self.add_output("\nProcess stopped by user.\n");
                self.status = "Stopped".into();
            }
            Err(error) => {
                self.process = Some(child);
                self.add_output(&format!("\nCould not stop process: {error}\n"));
            }
        }
    }

    fn process_finished(&mut self, status: ExitStatus) {
        self.running = false;
        self.process = None;
        self.add_output(&format!("\nProcess exited with status: {status}\n"));
        self.status = if status.success() {
            "Finished successfully".into()
        } else {
            "Finished with errors".into()
        };
    }

    fn create_project(&mut self) -> bool {
        let name = self.project_name.trim();
        if name.is_empty()
            || !name
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_alphabetic())
            || !name.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
        {
            self.add_output(
                "\nUse a project name containing only letters, numbers, hyphens, or underscores.\n",
            );
            return false;
        }

        let parent = PathBuf::from(self.project_parent.trim());
        let project = parent.join(name);

        if project.exists() {
            self.add_output(&format!("\nTarget already exists: {}\n", project.display()));
            return false;
        }

        match toolchains::create_project(&parent, name, self.create_kind) {
            Ok(project) => {
                if !project.starts_with(&self.catalog_root) {
                    if let Some(parent) = project.parent() {
                        self.set_catalog_root(parent.to_path_buf());
                    }
                }
                self.set_project(ProjectInfo {
                    path: project.clone(),
                    kind: self.create_kind,
                });
                self.add_output(&format!(
                    "Created {} project: {}\n",
                    self.create_kind.label(),
                    project.display()
                ));
                self.status = "Project created".into();
                true
            }
            Err(error) => {
                self.add_output(&format!("\n{error}\n"));
                false
            }
        }
    }

    fn open_project(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Select a supported project")
            .pick_folder()
        {
            if let Some(project) = catalog::detect_project(&folder) {
                if !folder.starts_with(&self.catalog_root) {
                    if let Some(parent) = folder.parent() {
                        self.set_catalog_root(parent.to_path_buf());
                    }
                }
                self.set_project(project);
                self.add_output(&format!("Opened project: {}\n", folder.display()));
            } else {
                self.add_output(
                    "\nSelected folder does not contain a recognized project manifest.\n",
                );
            }
        }
    }

    fn open_project_folder(&mut self) {
        let Some(project) = self.project.as_ref() else {
            self.add_output("\nOpen a project before opening its folder.\n");
            return;
        };

        #[cfg(target_os = "windows")]
        let result = Command::new("explorer.exe").arg(&project.path).spawn();
        #[cfg(target_os = "macos")]
        let result = Command::new("open").arg(&project.path).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let result = Command::new("xdg-open").arg(&project.path).spawn();

        if let Err(error) = result {
            self.add_output(&format!("\nCould not open project folder: {error}\n"));
        }
    }

    fn poll_background_work(&mut self) {
        while let Ok(line) = self.rx.try_recv() {
            self.add_output(line);
        }

        while let Ok((scanned_root, result)) = self.scan_rx.try_recv() {
            self.scanning = false;
            if scanned_root != self.catalog_root {
                self.refresh_projects();
                continue;
            }

            match result {
                Ok(projects) => {
                    self.projects = projects;
                    if let Some(project) = self.project.clone() {
                        if project.path.starts_with(&self.catalog_root) {
                            self.add_project_to_catalog(&project);
                        }
                    }
                    self.status = format!("Found {} project(s)", self.projects.len());
                }
                Err(error) => {
                    self.status = "Project scan failed".into();
                    self.add_output(&format!("\n{error}\n"));
                }
            }
        }

        if self.running {
            if let Some(mut child) = self.process.take() {
                match child.try_wait() {
                    Ok(Some(status)) => self.process_finished(status),
                    Ok(None) => self.process = Some(child),
                    Err(error) => {
                        self.running = false;
                        self.process = None;
                        self.add_output(&format!("\nCould not check process status: {error}\n"));
                        self.status = "Process error".into();
                    }
                }
            }
        }
    }
}

impl eframe::App for ProjectManager {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background_work();
        ctx.request_repaint_after(Duration::from_millis(100));
        self.render(ctx);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(
            CATALOG_ROOT_KEY,
            self.catalog_root.to_string_lossy().into_owned(),
        );
        storage.set_string(
            ACTIVE_PROJECT_KEY,
            self.project
                .as_ref()
                .map(|project| project.path.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
    }
}

pub(crate) fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([900.0, 600.0])
            .with_resizable(true)
            .with_title("Project Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "Project Manager",
        options,
        Box::new(|creation_context| {
            theme::apply(&creation_context.egui_ctx);
            let root = creation_context
                .storage
                .and_then(|storage| storage.get_string(CATALOG_ROOT_KEY));
            let project = creation_context
                .storage
                .and_then(|storage| storage.get_string(ACTIVE_PROJECT_KEY));
            Ok(Box::new(ProjectManager::with_saved_state(root, project)))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_bounded() {
        let mut manager = ProjectManager::with_saved_state(None, None);
        manager.add_output("x".repeat(100_001));

        assert!(manager.output.chars().count() <= 100_000);
        assert_eq!(manager.output.chars().next(), Some('x'));
    }
}

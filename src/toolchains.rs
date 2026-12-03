use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::catalog::{ProjectInfo, ProjectKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProjectAction {
    Build,
    Run,
    Test,
    Check,
    Format,
    Lint,
}

impl ProjectAction {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Build => "Build",
            Self::Run => "Run",
            Self::Test => "Test",
            Self::Check => "Check",
            Self::Format => "Format",
            Self::Lint => "Lint",
        }
    }
}

pub(crate) struct CommandSpec {
    pub(crate) program: String,
    pub(crate) args: Vec<String>,
    pub(crate) batch_file: bool,
}

fn spec(program: &str, args: &[&str]) -> CommandSpec {
    CommandSpec {
        program: program.into(),
        args: args.iter().map(|arg| (*arg).into()).collect(),
        batch_file: false,
    }
}

fn npm_spec(args: &[&str]) -> CommandSpec {
    CommandSpec {
        program: if cfg!(target_os = "windows") {
            "npm.cmd".into()
        } else {
            "npm".into()
        },
        args: args.iter().map(|arg| (*arg).into()).collect(),
        batch_file: cfg!(target_os = "windows"),
    }
}

pub(crate) fn actions(project: &ProjectInfo) -> Vec<ProjectAction> {
    match project.kind {
        ProjectKind::Rust => vec![
            ProjectAction::Build,
            ProjectAction::Run,
            ProjectAction::Test,
            ProjectAction::Check,
            ProjectAction::Format,
            ProjectAction::Lint,
        ],
        ProjectKind::Python => {
            let mut actions = Vec::new();
            if python_entrypoint(&project.path).is_some() {
                actions.push(ProjectAction::Run);
            }
            actions.extend([
                ProjectAction::Test,
                ProjectAction::Check,
                ProjectAction::Format,
            ]);
            actions
        }
        ProjectKind::Node => vec![
            ProjectAction::Build,
            ProjectAction::Run,
            ProjectAction::Test,
            ProjectAction::Lint,
        ],
        ProjectKind::Go => vec![
            ProjectAction::Build,
            ProjectAction::Run,
            ProjectAction::Test,
            ProjectAction::Check,
            ProjectAction::Format,
        ],
        ProjectKind::DotNet => vec![
            ProjectAction::Build,
            ProjectAction::Run,
            ProjectAction::Test,
            ProjectAction::Check,
            ProjectAction::Format,
        ],
        ProjectKind::Maven => vec![
            ProjectAction::Build,
            ProjectAction::Test,
            ProjectAction::Check,
        ],
        ProjectKind::Gradle => vec![
            ProjectAction::Build,
            ProjectAction::Test,
            ProjectAction::Check,
        ],
        ProjectKind::CMake => vec![ProjectAction::Build, ProjectAction::Check],
    }
}

pub(crate) fn command_for(project: &ProjectInfo, action: ProjectAction) -> Option<CommandSpec> {
    let command = match (project.kind, action) {
        (ProjectKind::Rust, ProjectAction::Build) => spec("cargo", &["build"]),
        (ProjectKind::Rust, ProjectAction::Run) => spec("cargo", &["run"]),
        (ProjectKind::Rust, ProjectAction::Test) => spec("cargo", &["test"]),
        (ProjectKind::Rust, ProjectAction::Check) => spec("cargo", &["check"]),
        (ProjectKind::Rust, ProjectAction::Format) => spec("cargo", &["fmt"]),
        (ProjectKind::Rust, ProjectAction::Lint) => {
            spec("cargo", &["clippy", "--", "-D", "warnings"])
        }
        (ProjectKind::Python, ProjectAction::Run) => {
            let script = python_entrypoint(&project.path)?;
            python_spec(&[script])
        }
        (ProjectKind::Python, ProjectAction::Test) => python_spec(&["-m", "pytest"]),
        (ProjectKind::Python, ProjectAction::Check) => python_spec(&["-m", "compileall", "."]),
        (ProjectKind::Python, ProjectAction::Format) => python_spec(&["-m", "black", "."]),
        (ProjectKind::Node, ProjectAction::Build) => npm_spec(&["run", "build"]),
        (ProjectKind::Node, ProjectAction::Run) => npm_spec(&["start"]),
        (ProjectKind::Node, ProjectAction::Test) => npm_spec(&["test"]),
        (ProjectKind::Node, ProjectAction::Lint) => npm_spec(&["run", "lint"]),
        (ProjectKind::Go, ProjectAction::Build) => spec("go", &["build", "./..."]),
        (ProjectKind::Go, ProjectAction::Run) => spec("go", &["run", "."]),
        (ProjectKind::Go, ProjectAction::Test) => spec("go", &["test", "./..."]),
        (ProjectKind::Go, ProjectAction::Check) => spec("go", &["vet", "./..."]),
        (ProjectKind::Go, ProjectAction::Format) => spec("go", &["fmt", "./..."]),
        (ProjectKind::DotNet, ProjectAction::Build) => spec("dotnet", &["build"]),
        (ProjectKind::DotNet, ProjectAction::Run) => spec("dotnet", &["run"]),
        (ProjectKind::DotNet, ProjectAction::Test) => spec("dotnet", &["test"]),
        (ProjectKind::DotNet, ProjectAction::Check) => {
            spec("dotnet", &["format", "--verify-no-changes"])
        }
        (ProjectKind::DotNet, ProjectAction::Format) => spec("dotnet", &["format"]),
        (ProjectKind::Maven, ProjectAction::Build) => {
            maven_spec(&project.path, &["package", "-DskipTests"])
        }
        (ProjectKind::Maven, ProjectAction::Test) => maven_spec(&project.path, &["test"]),
        (ProjectKind::Maven, ProjectAction::Check) => maven_spec(&project.path, &["verify"]),
        (ProjectKind::Gradle, ProjectAction::Build) => gradle_spec(&project.path, &["build"]),
        (ProjectKind::Gradle, ProjectAction::Test) => gradle_spec(&project.path, &["test"]),
        (ProjectKind::Gradle, ProjectAction::Check) => gradle_spec(&project.path, &["check"]),
        (ProjectKind::CMake, ProjectAction::Build) => spec("cmake", &["--build", "build"]),
        (ProjectKind::CMake, ProjectAction::Check) => spec("cmake", &["-S", ".", "-B", "build"]),
        _ => return None,
    };
    Some(command)
}

fn python_spec(args: &[&str]) -> CommandSpec {
    spec(
        if cfg!(target_os = "windows") {
            "python"
        } else {
            "python3"
        },
        args,
    )
}

fn python_entrypoint(project: &Path) -> Option<&'static str> {
    ["main.py", "app.py"]
        .into_iter()
        .find(|filename| project.join(filename).is_file())
}

fn maven_spec(project: &Path, args: &[&str]) -> CommandSpec {
    wrapper_spec(project, "mvnw", "mvnw.cmd", "mvn", "mvn.cmd", args)
}

fn gradle_spec(project: &Path, args: &[&str]) -> CommandSpec {
    wrapper_spec(
        project,
        "gradlew",
        "gradlew.bat",
        "gradle",
        "gradle.bat",
        args,
    )
}

fn wrapper_spec(
    project: &Path,
    unix_wrapper: &str,
    windows_wrapper: &str,
    unix_global: &str,
    windows_global: &str,
    args: &[&str],
) -> CommandSpec {
    let windows = cfg!(target_os = "windows");
    let wrapper = project.join(if windows {
        windows_wrapper
    } else {
        unix_wrapper
    });
    let uses_wrapper = wrapper.is_file();
    CommandSpec {
        program: if uses_wrapper {
            wrapper.display().to_string()
        } else if windows {
            windows_global.into()
        } else {
            unix_global.into()
        },
        args: args.iter().map(|arg| (*arg).into()).collect(),
        batch_file: windows,
    }
}

pub(crate) fn create_project(
    parent: &Path,
    name: &str,
    kind: ProjectKind,
) -> Result<PathBuf, String> {
    if !ProjectKind::creatable().contains(&kind) {
        return Err(format!(
            "Creating {} projects is not supported yet.",
            kind.label()
        ));
    }

    let project = parent.join(name);
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "Could not access parent directory {}: {error}",
            parent.display()
        )
    })?;

    match kind {
        ProjectKind::Rust => {
            let cargo = if cfg!(target_os = "windows") {
                "cargo.exe"
            } else {
                "cargo"
            };
            let output = Command::new(cargo)
                .current_dir(parent)
                .args(["new", "--bin", name])
                .output()
                .map_err(|error| format!("Failed to run Cargo: {error}"))?;
            if !output.status.success() {
                return Err(format!(
                    "Cargo new failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        }
        ProjectKind::Python => {
            create_directory(&project)?;
            write_file(
                &project.join("pyproject.toml"),
                &format!(
                    "[project]\nname = \"{name}\"\nversion = \"0.1.0\"\nrequires-python = \">=3.9\"\n"
                ),
            )?;
            write_file(
                &project.join("main.py"),
                "def main():\n    print(\"Hello from Python!\")\n\n\nif __name__ == \"__main__\":\n    main()\n",
            )?;
        }
        ProjectKind::Node => {
            create_directory(&project)?;
            write_file(
                &project.join("package.json"),
                &format!(
                    "{{\n  \"name\": \"{}\",\n  \"version\": \"0.1.0\",\n  \"type\": \"module\",\n  \"scripts\": {{\n    \"build\": \"node --check index.js\",\n    \"start\": \"node index.js\",\n    \"test\": \"node --test\",\n    \"lint\": \"node --check index.js\"\n  }}\n}}\n",
                    name.to_ascii_lowercase()
                ),
            )?;
            write_file(
                &project.join("index.js"),
                "console.log(\"Hello from Node.js!\");\n",
            )?;
        }
        ProjectKind::Go => {
            create_directory(&project)?;
            write_file(
                &project.join("go.mod"),
                &format!(
                    "module example.com/{}\n\ngo 1.22\n",
                    name.to_ascii_lowercase()
                ),
            )?;
            write_file(
                &project.join("main.go"),
                "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(\"Hello from Go!\")\n}\n",
            )?;
        }
        _ => {
            return Err(format!(
                "Creating {} projects is not supported yet.",
                kind_label(kind)
            ));
        }
    }

    Ok(project)
}

fn create_directory(path: &Path) -> Result<(), String> {
    fs::create_dir(path).map_err(|error| {
        format!(
            "Could not create project directory {}: {error}",
            path.display()
        )
    })
}

fn write_file(path: &Path, contents: &str) -> Result<(), String> {
    fs::write(path, contents)
        .map_err(|error| format!("Could not write {}: {error}", path.display()))
}

fn kind_label(kind: ProjectKind) -> &'static str {
    kind.label()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::detect_project;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn generated_python_node_and_go_projects_are_detectable_and_runnable() {
        let root = std::env::temp_dir().join(format!(
            "project-manager-templates-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let cases = [
            ("python-app", ProjectKind::Python),
            ("node-app", ProjectKind::Node),
            ("go-app", ProjectKind::Go),
        ];

        for (name, kind) in cases {
            let path = create_project(&root, name, kind).unwrap();
            let detected = detect_project(&path).unwrap();
            assert_eq!(detected.kind, kind);
            assert!(actions(&detected).contains(&ProjectAction::Run));
            assert!(command_for(&detected, ProjectAction::Run).is_some());
        }

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn python_project_without_entrypoint_does_not_offer_run() {
        let root = std::env::temp_dir().join(format!(
            "project-manager-python-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("pyproject.toml"), "[project]\nname=\"library\"\n").unwrap();

        let project = detect_project(&root).unwrap();
        assert!(!actions(&project).contains(&ProjectAction::Run));
        assert!(command_for(&project, ProjectAction::Run).is_none());
        fs::remove_dir_all(root).unwrap();
    }
}

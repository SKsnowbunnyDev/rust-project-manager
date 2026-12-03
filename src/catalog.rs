use std::{
    fs,
    path::{Path, PathBuf},
};

const MAX_SCAN_DEPTH: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectInfo {
    pub(crate) path: PathBuf,
    pub(crate) kind: ProjectKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProjectKind {
    Rust,
    Python,
    Node,
    Go,
    DotNet,
    Maven,
    Gradle,
    CMake,
}

impl ProjectKind {
    pub(crate) const fn all() -> &'static [Self] {
        &[
            Self::Rust,
            Self::Python,
            Self::Node,
            Self::Go,
            Self::DotNet,
            Self::Maven,
            Self::Gradle,
            Self::CMake,
        ]
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Node => "Node.js / TypeScript",
            Self::Go => "Go",
            Self::DotNet => ".NET",
            Self::Maven => "Java · Maven",
            Self::Gradle => "Java · Gradle",
            Self::CMake => "C / C++ · CMake",
        }
    }

    pub(crate) const fn icon(self) -> &'static str {
        match self {
            Self::Rust => "R",
            Self::Python => "Py",
            Self::Node => "JS",
            Self::Go => "Go",
            Self::DotNet => "C#",
            Self::Maven | Self::Gradle => "J",
            Self::CMake => "C++",
        }
    }

    pub(crate) const fn creatable() -> &'static [Self] {
        &[Self::Rust, Self::Python, Self::Node, Self::Go]
    }
}

pub(crate) fn detect_project(directory: &Path) -> Option<ProjectInfo> {
    let kind = if directory.join("Cargo.toml").is_file() {
        ProjectKind::Rust
    } else if directory.join("pyproject.toml").is_file()
        || directory.join("setup.py").is_file()
        || directory.join("setup.cfg").is_file()
        || directory.join("requirements.txt").is_file()
        || directory.join("Pipfile").is_file()
        || directory.join("main.py").is_file()
        || directory.join("app.py").is_file()
    {
        ProjectKind::Python
    } else if directory.join("package.json").is_file() {
        ProjectKind::Node
    } else if directory.join("go.mod").is_file() {
        ProjectKind::Go
    } else if contains_extension(directory, &["sln", "slnx", "csproj"]) {
        ProjectKind::DotNet
    } else if directory.join("pom.xml").is_file() {
        ProjectKind::Maven
    } else if directory.join("build.gradle").is_file()
        || directory.join("build.gradle.kts").is_file()
    {
        ProjectKind::Gradle
    } else if directory.join("CMakeLists.txt").is_file() {
        ProjectKind::CMake
    } else {
        return None;
    };

    Some(ProjectInfo {
        path: directory.to_path_buf(),
        kind,
    })
}

fn contains_extension(directory: &Path, extensions: &[&str]) -> bool {
    fs::read_dir(directory)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            entry
                .path()
                .extension()?
                .to_str()
                .map(str::to_ascii_lowercase)
        })
        .any(|extension| {
            extensions
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
        })
}

pub(crate) fn scan_projects(root: &Path) -> std::io::Result<Vec<ProjectInfo>> {
    let mut projects = Vec::new();
    scan_projects_at(root, 0, &mut projects)?;
    projects.sort_by_key(|project| project.path.to_string_lossy().to_lowercase());
    Ok(projects)
}

fn scan_projects_at(
    directory: &Path,
    depth: usize,
    projects: &mut Vec<ProjectInfo>,
) -> std::io::Result<()> {
    if let Some(project) = detect_project(directory) {
        projects.push(project);
    }

    if depth >= MAX_SCAN_DEPTH {
        return Ok(());
    }

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        if matches!(
            entry.file_name().to_str(),
            Some(".git" | ".hg" | ".svn" | "target" | "node_modules" | "vendor" | "dist")
                | Some("build" | ".cargo" | ".rustup" | ".cache" | ".venv" | "venv")
        ) {
            continue;
        }

        scan_projects_at(&entry.path(), depth + 1, projects)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "project-manager-scan-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn discovers_multiple_languages_and_skips_generated_folders() {
        let root = temporary_root();
        let rust = root.join("rust-app");
        let python = root.join("group").join("python-app");
        let node_modules = root.join("node_modules").join("dependency");
        fs::create_dir_all(&rust).unwrap();
        fs::create_dir_all(&python).unwrap();
        fs::create_dir_all(&node_modules).unwrap();
        fs::write(rust.join("Cargo.toml"), "[package]\nname = \"rust-app\"\n").unwrap();
        fs::write(
            python.join("pyproject.toml"),
            "[project]\nname = \"python-app\"\n",
        )
        .unwrap();
        fs::write(node_modules.join("package.json"), "{}").unwrap();

        let projects = scan_projects(&root).unwrap();
        assert_eq!(projects.len(), 2);
        assert!(
            projects
                .iter()
                .any(|project| project.kind == ProjectKind::Rust)
        );
        assert!(
            projects
                .iter()
                .any(|project| project.kind == ProjectKind::Python)
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn recognizes_node_go_dotnet_java_and_cmake_markers() {
        let root = temporary_root();
        let cases = [
            ("node", "package.json", ProjectKind::Node),
            ("go", "go.mod", ProjectKind::Go),
            ("dotnet", "sample.csproj", ProjectKind::DotNet),
            ("maven", "pom.xml", ProjectKind::Maven),
            ("gradle", "build.gradle.kts", ProjectKind::Gradle),
            ("cpp", "CMakeLists.txt", ProjectKind::CMake),
        ];

        for (directory, marker, _) in cases {
            let project = root.join(directory);
            fs::create_dir_all(&project).unwrap();
            fs::write(project.join(marker), "").unwrap();
        }

        for (directory, _, expected_kind) in cases {
            assert_eq!(
                detect_project(&root.join(directory)).unwrap().kind,
                expected_kind
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
}

# rust-project-manager

A desktop multi-language project manager built with `eframe` and `egui`.

## Features

- Dark, compact workspace UI with a navigation rail and project table
- Discover Rust, Python, Node.js, Go, .NET, Java, and CMake projects recursively
  under a folder you choose
- Search projects by name or path, refresh the catalog, and switch the active project
- Remember the selected projects folder and active project between launches
- Open a project directly or open its folder in the system file browser
- Create starter projects for Rust, Python, Node.js, and Go
- Run each project's available build, run, test, check, format, and lint commands
- Stop a running command and monitor its live output and status

Project discovery runs in the background, skips generated/dependency folders such
as `target`, `node_modules`, and `vendor`, and searches up to six directory levels.
Language actions use the installed toolchain and, where applicable, project scripts
or wrappers (such as npm scripts and Maven/Gradle wrappers).

## Source layout

- `src/app.rs` owns application state and process management
- `src/app/ui/` contains separate header, navigation, project list, output,
  creation dialog, and shared widget modules
- `src/catalog.rs` detects and discovers supported project types
- `src/toolchains.rs` maps project types to commands and starter templates
- `src/theme.rs` defines the dark color palette and egui styles

## Run

```powershell
cargo run
```

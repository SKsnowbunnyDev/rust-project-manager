# rust-project-manager

A desktop Rust project workflow manager built with `eframe` and `egui`.

## Features

- Dark, compact workspace UI with a navigation rail and project table
- Discover Cargo projects recursively under a folder you choose
- Search projects by name or path, refresh the catalog, and switch the active project
- Remember the selected projects folder and active project between launches
- Open a project directly or open its folder in the system file browser
- Create new binary Cargo projects
- Build, run, test, check, format-check, and run Clippy for the active project
- Stop a running Cargo command and monitor its live output and status

Project discovery runs in the background and skips generated and dependency folders
such as `target`, `node_modules`, and `vendor`. It searches up to six directory
levels beneath the selected folder.

## Source layout

- `src/app.rs` owns application state, project actions, and Cargo processes
- `src/app/ui.rs` contains the workspace, navigation, and output views
- `src/catalog.rs` discovers Cargo projects
- `src/theme.rs` defines the dark color palette and egui styles

## Run

```powershell
cargo run
```

mod create_dialog;
mod header;
mod navigation;
mod output;
mod projects;
mod widgets;

use eframe::egui;

use super::{ProjectManager, View};

impl ProjectManager {
    pub(super) fn render(&mut self, ctx: &egui::Context) {
        header::render(self, ctx);
        navigation::render(self, ctx);

        match self.view {
            View::Projects => projects::render(self, ctx),
            View::Output => output::render(self, ctx),
        }

        if self.show_create_project {
            create_dialog::render(self, ctx);
        }
    }
}

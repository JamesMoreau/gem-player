use egui::{MenuBar, Ui};

use crate::{GemPlayer, commands::GemCommand};

pub fn menu_ui(ui: &mut Ui, gem: &mut GemPlayer) {
    MenuBar::new().ui(ui, |ui| {
        ui.add_space(8.0);

        ui.menu_button(t!("file"), |ui| {
            if ui.button(t!("quit")).clicked() {
                gem.commands.push(GemCommand::Quit);
                ui.close();
            }
        });

        ui.add_space(16.0);

        ui.menu_button(t!("view"), |ui| {
        });

        ui.add_space(16.0);

        ui.menu_button(t!("help"), |ui| {
            if ui.button(t!("report_issue")).clicked() {
                gem.commands.push(GemCommand::ReportIssue);
                ui.close();
            }
        });
    });
}
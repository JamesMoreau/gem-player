use egui::{MenuBar, Ui};

use crate::{GemPlayer, commands::GemCommand};

pub fn menu_ui(ui: &mut Ui, gem: &mut GemPlayer) {
    MenuBar::new().ui(ui, |ui| {
        ui.menu_button(t!("file"), |ui| {
            if ui.button(t!("close_window")).clicked() {
                gem.commands.push(GemCommand::Quit);
                ui.close();
            }
        });

        ui.menu_button(t!("help"), |ui| {
            if ui.button(t!("report_issue")).clicked() {
                gem.commands.push(GemCommand::ReportIssue);
                ui.close();
            }
        });
    });
}
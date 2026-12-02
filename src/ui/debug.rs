use egui::{CentralPanel, CollapsingHeader, Context, Label, ScrollArea, Ui, ViewportBuilder, ViewportId, ViewportInfo};

use crate::{
    APP_NAME, GemPlayer,
    ui::{toasts::warning_toast, widgets::artwork::artwork_ui},
};

pub fn debug_window(ctx: &Context, gem: &mut GemPlayer) {
    if !gem.ui.debug_menu_open {
        return;
    }

    let gem_viewport = ctx.input(|i| i.viewport().clone());

    let viewport_id = ViewportId::from_hash_of("debug_window");

    let viewport_builder = ViewportBuilder::default()
        .with_title(format!("{} Debug", APP_NAME))
        .with_inner_size([350.0, 400.0])
        .with_min_inner_size([470.0, 300.0]);

    let close_requested = ctx.show_viewport_immediate(viewport_id, viewport_builder, |ui, _class| {
        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                debug_ui(ui, ctx, &gem_viewport, gem);
            });
        });

        ui.ctx().input(|i| i.viewport().close_requested())
    });

    if close_requested {
        gem.ui.debug_menu_open = false;
    }
}

fn debug_ui(ui: &mut Ui, ctx: &Context, gem_viewport: &ViewportInfo, gem: &mut GemPlayer) {
    CollapsingHeader::new("Window Information").default_open(false).show(ui, |ui| {
        gem_viewport.ui(ui);
    });

    ui.add_space(8.0);

    CollapsingHeader::new("egui Debug Options").default_open(true).show(ui, |ui| {
        let mut debug_options = ctx.global_style().debug;

        debug_options.ui(ui);

        ctx.global_style_mut(|style| {
            style.debug = debug_options;
        });
    });

    CollapsingHeader::new("Artwork Cache").default_open(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width(150.0);

                ui.label("Default");
                artwork_ui(ui, &gem.artwork_cache.default, 64.0);

                ui.add(Label::new(&gem.artwork_cache.default).truncate())
            });

            ui.vertical(|ui| {
                ui.set_max_width(150.0);

                ui.label("Playing");
                artwork_ui(ui, gem.artwork_cache.uri(), 64.0);

                let uri = gem.artwork_cache.playing.as_deref().unwrap_or("None");

                ui.add(Label::new(uri).truncate());
            });
        });
    });

    CollapsingHeader::new("Miscellaneous").default_open(false).show(ui, |ui| {
        if ui.button("Add toast").clicked() {
            warning_toast(&mut gem.ui.toasts, "The test toast is burnt!");
        }
    });
}

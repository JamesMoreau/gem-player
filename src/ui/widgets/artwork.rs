use egui::{Image, TextureFilter, TextureOptions, Ui, Vec2};


pub fn artwork_ui(ui: &mut Ui, uri: &str, width: f32) {
    ui.add(
        Image::from_uri(uri)
            .texture_options(TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear)))
            .show_loading_spinner(false)
            .fit_to_exact_size(Vec2::splat(width))
            .maintain_aspect_ratio(false)
            .corner_radius(4.0),
    );
}
